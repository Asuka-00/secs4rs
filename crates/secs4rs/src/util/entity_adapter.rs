//! Entity 事件适配器：SxFy 分发 + 自动 SxF0 / S9Fy 路由。
//! Entity event adapter: SxFy dispatch + automatic SxF0 / S9Fy routing.
//!
//! 通信器 I/O 经 [`EntityReplySink`] 注入。
//! Communicator I/O is injected via [`EntityReplySink`].

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::secs2;
use crate::SecsMessage;

/// 自动应答时适配器所需的副作用（发送 / S9Fx）。
/// Side-effects the adapter needs when auto-replying (send / S9Fx).
pub trait EntityReplySink {
    fn device_id(&self) -> i32;
    fn session_id(&self) -> i32;

    /// 仅头应答路径。 / Header reply path.
    fn send_reply(&mut self, primary: &dyn SecsMessage, strm: i32, func: i32, wbit: bool);

    /// GEM S9F1 无法识别的 Device-ID。 / GEM S9F1 Unrecognized Device-ID.
    fn s9f1(&mut self, msg: &dyn SecsMessage);
    /// GEM S9F3 无法识别的 Stream。 / GEM S9F3 Unrecognized Stream.
    fn s9f3(&mut self, msg: &dyn SecsMessage);
    /// GEM S9F5 无法识别的 Function。 / GEM S9F5 Unrecognized Function.
    fn s9f5(&mut self, msg: &dyn SecsMessage);
    /// GEM S9F7 非法数据（监听遇到 SECS-II 错误）。
    /// GEM S9F7 Illegal Data (listener hit SECS-II error).
    fn s9f7(&mut self, msg: &dyn SecsMessage);
}

/// 报文接收监听。
/// Message receive listener.
///
/// 返回 `Err(secs2::Error)` 以触发 S9F7。
/// Return `Err(secs2::Error)` to trigger S9F7.
pub type EntityMessageListener =
    Arc<dyn Fn(&dyn SecsMessage) -> Result<(), secs2::Error> + Send + Sync + 'static>;

/// 可通信状态监听。 / Communicatable state listener.
pub type EntityStateListener = Arc<dyn Fn(bool) + Send + Sync + 'static>;

/// Entity 事件适配器。 / Entity event adapter.
pub struct EntityEventAdapter {
    msg_listeners: Mutex<HashMap<(i32, i32), EntityMessageListener>>,
    state_listeners: Mutex<Vec<EntityStateListener>>,
    reply_sxf0: AtomicBool,
    reply_s9fy: AtomicBool,
}

impl Default for EntityEventAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl EntityEventAdapter {
    /// 新建适配器。 / Create an adapter.
    pub fn new() -> Self {
        Self {
            msg_listeners: Mutex::new(HashMap::new()),
            state_listeners: Mutex::new(Vec::new()),
            reply_sxf0: AtomicBool::new(false),
            reply_s9fy: AtomicBool::new(false),
        }
    }

    /// 设置是否自动应答 SxF0。 / Set whether to auto-reply SxF0.
    pub fn set_reply_sxf0(&self, do_reply: bool) {
        self.reply_sxf0.store(do_reply, Ordering::SeqCst);
    }

    /// 设置是否自动发送 S9Fy。 / Set whether to auto-send S9Fy.
    pub fn set_reply_s9fy(&self, do_reply: bool) {
        self.reply_s9fy.store(do_reply, Ordering::SeqCst);
    }

    pub fn is_reply_sxf0(&self) -> bool {
        self.reply_sxf0.load(Ordering::SeqCst)
    }

    pub fn is_reply_s9fy(&self) -> bool {
        self.reply_s9fy.load(Ordering::SeqCst)
    }

    /// 按 stream/function 注册（每个 SxFy 一个槽）。
    /// Register by stream/function only (one slot per SxFy).
    ///
    /// 新注册返回 `true`；该 SxFy 已有监听则 `false`。
    /// Returns `true` if newly registered; `false` if SxFy already had a listener.
    pub fn add_message_receive_listener<F>(&self, strm: i32, func: i32, listener: F) -> bool
    where
        F: Fn(&dyn SecsMessage) -> Result<(), secs2::Error> + Send + Sync + 'static,
    {
        let mut g = self.msg_listeners.lock().expect("msg listeners");
        use std::collections::hash_map::Entry;
        match g.entry((strm, func)) {
            Entry::Vacant(e) => {
                e.insert(Arc::new(listener));
                true
            }
            Entry::Occupied(_) => false,
        }
    }

    /// 移除报文接收监听。 / Remove a message receive listener.
    pub fn remove_message_receive_listener(&self, strm: i32, func: i32) -> bool {
        self.msg_listeners
            .lock()
            .expect("msg listeners")
            .remove(&(strm, func))
            .is_some()
    }

    /// 添加可通信状态变化监听（始终返回 true）。
    /// Add a communicatable state-change listener (always returns true).
    pub fn add_communicatable_state_change_listener<F>(&self, listener: F) -> bool
    where
        F: Fn(bool) + Send + Sync + 'static,
    {
        self.state_listeners
            .lock()
            .expect("state listeners")
            .push(Arc::new(listener));
        true
    }

    /// 通知可通信状态变化。 / Notify communicatable state change.
    pub fn changed(&self, communicatable: bool) {
        let snap: Vec<EntityStateListener> = self
            .state_listeners
            .lock()
            .expect("state listeners")
            .clone();
        for l in snap {
            l(communicatable);
        }
    }

    /// 按协议规则分发 / 自动 SxF0 / S9Fy。
    /// Dispatch / auto SxF0 / S9Fy per protocol rules.
    pub fn received(&self, message: &dyn SecsMessage, sink: &mut dyn EntityReplySink) {
        if equals_device_id_or_session_id(message, sink.device_id(), sink.session_id()) {
            let strm = message.get_stream();
            let func = message.get_function();

            let (matched, stream_known) = {
                let g = self.msg_listeners.lock().expect("msg listeners");
                let matched = g.get(&(strm, func)).cloned();
                let stream_known = g.keys().any(|(s, _)| *s == strm);
                (matched, stream_known)
            };

            if let Some(listener) = matched {
                match listener(message) {
                    Ok(()) => {}
                    Err(_secs2) => {
                        // S9F7：监听处理报文时数据非法（与其他自动 S9Fy 一样受开关控制）。
                        // S9F7: illegal data while listener processed the message
                        // (gated like other auto S9Fy replies).
                        if self.is_reply_s9fy() {
                            sink.s9f7(message);
                        }
                    }
                }
            } else {
                let wbit = message.wbit();
                let sxf0 = self.is_reply_sxf0();
                let s9 = self.is_reply_s9fy();

                if stream_known {
                    // 无法识别的 Function → 可选 SxF0 + S9F5
                    // Unrecognized Function → optional SxF0 + S9F5
                    if wbit && sxf0 {
                        sink.send_reply(message, strm, 0, false);
                    }
                    if s9 {
                        sink.s9f5(message);
                    }
                } else {
                    // 无法识别的 Stream → 可选 S0F0 + S9F3
                    // Unrecognized Stream → optional S0F0 + S9F3
                    if wbit && sxf0 {
                        sink.send_reply(message, 0, 0, false);
                    }
                    if s9 {
                        sink.s9f3(message);
                    }
                }
            }
        } else if self.is_reply_s9fy() {
            // S9F1：无法识别的 Device-ID / S9F1: unrecognized Device-ID
            sink.s9f1(message);
        }
    }
}

/// Device-ID / Session-ID 匹配。
/// Device/session id match.
///
/// 负 id 回退到 session；任一侧仍为负则 false。
/// Negative ids fall back to session; if either side remains negative → false.
pub fn equals_device_id_or_session_id(
    message: &dyn SecsMessage,
    comm_device_id: i32,
    comm_session_id: i32,
) -> bool {
    let mut msg_id = message.device_id();
    let mut comm_id = comm_device_id;
    if msg_id < 0 {
        msg_id = message.session_id();
    }
    if comm_id < 0 {
        comm_id = comm_session_id;
    }
    if msg_id < 0 || comm_id < 0 {
        return false;
    }
    msg_id == comm_id
}

/// S9Fx 的 SECS-II 体：Binary(MHEAD) = 参考报文 10 字节头。
/// SECS-II body for S9Fx: Binary(MHEAD) = ref message header-10-bytes.
pub fn s9_mhead_body(ref_header10: &[u8; 10]) -> secs2::Result<crate::secs2::Secs2> {
    crate::secs2::Secs2::binary(ref_header10.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hsms::HsmsMessage;
    use crate::secs2::Secs2;
    use std::sync::atomic::AtomicUsize;

    #[derive(Default)]
    struct Rec {
        device: i32,
        session: i32,
        replies: Vec<(i32, i32, bool)>,
        s9: Vec<i32>,
    }

    impl EntityReplySink for Rec {
        fn device_id(&self) -> i32 {
            self.device
        }
        fn session_id(&self) -> i32 {
            self.session
        }
        fn send_reply(&mut self, _p: &dyn SecsMessage, strm: i32, func: i32, wbit: bool) {
            self.replies.push((strm, func, wbit));
        }
        fn s9f1(&mut self, _: &dyn SecsMessage) {
            self.s9.push(1);
        }
        fn s9f3(&mut self, _: &dyn SecsMessage) {
            self.s9.push(3);
        }
        fn s9f5(&mut self, _: &dyn SecsMessage) {
            self.s9.push(5);
        }
        fn s9f7(&mut self, _: &dyn SecsMessage) {
            self.s9.push(7);
        }
    }

    /// DATA 头：session=10，stream/func/W-bit，sys=AA BB CC DD
    /// DATA header: session=10, stream/func/W-bit, sys=AA BB CC DD
    fn data_msg(session: i32, stream: u8, func: u8, wbit: bool) -> HsmsMessage {
        let mut h = [0u8; 10];
        h[0] = (session >> 8) as u8;
        h[1] = session as u8;
        h[2] = stream | if wbit { 0x80 } else { 0 };
        h[3] = func;
        h[4] = 0; // p-type DATA
        h[5] = 0; // s-type DATA
        h[6] = 0xAA;
        h[7] = 0xBB;
        h[8] = 0xCC;
        h[9] = 0xDD;
        HsmsMessage::of_with_body(&h, Secs2::empty()).unwrap()
    }

    #[test]
    fn entity_dispatch_matched_listener() {
        let ad = EntityEventAdapter::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let h = Arc::clone(&hits);
        assert!(ad.add_message_receive_listener(1, 1, move |_| {
            h.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));
        // 同一 SxFy 二次注册 → false / second register same SxFy → false
        assert!(!ad.add_message_receive_listener(1, 1, |_| Ok(())));

        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        ad.received(&data_msg(10, 1, 1, true), &mut sink);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert!(sink.replies.is_empty());
        assert!(sink.s9.is_empty());
    }

    #[test]
    fn entity_unrecognized_function_sxf0_and_s9f5() {
        let ad = EntityEventAdapter::new();
        ad.add_message_receive_listener(1, 1, |_| Ok(())); // stream 1 已知 / stream 1 known
        ad.set_reply_sxf0(true);
        ad.set_reply_s9fy(true);

        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        // S1F99 W — 已知 stream 上的未知 function
        // S1F99 W — unknown function on known stream
        ad.received(&data_msg(10, 1, 99, true), &mut sink);
        assert_eq!(sink.replies, vec![(1, 0, false)]); // S1F0
        assert_eq!(sink.s9, vec![5]);
    }

    #[test]
    fn entity_unrecognized_stream_s0f0_and_s9f3() {
        let ad = EntityEventAdapter::new();
        ad.add_message_receive_listener(1, 1, |_| Ok(()));
        ad.set_reply_sxf0(true);
        ad.set_reply_s9fy(true);

        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        ad.received(&data_msg(10, 5, 1, true), &mut sink);
        assert_eq!(sink.replies, vec![(0, 0, false)]); // S0F0
        assert_eq!(sink.s9, vec![3]);
    }

    #[test]
    fn entity_wrong_device_s9f1() {
        let ad = EntityEventAdapter::new();
        ad.set_reply_s9fy(true);
        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        ad.received(&data_msg(20, 1, 1, true), &mut sink);
        assert_eq!(sink.s9, vec![1]);
        assert!(sink.replies.is_empty());
    }

    #[test]
    fn entity_flags_off_no_auto_reply() {
        let ad = EntityEventAdapter::new();
        ad.add_message_receive_listener(1, 1, |_| Ok(()));
        // 标志默认 false / flags default false
        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        ad.received(&data_msg(10, 1, 99, true), &mut sink);
        assert!(sink.replies.is_empty());
        assert!(sink.s9.is_empty());
    }

    #[test]
    fn entity_listener_secs2_error_s9f7() {
        let ad = EntityEventAdapter::new();
        ad.set_reply_s9fy(true);
        ad.add_message_receive_listener(1, 1, |_| Err(secs2::Error::IllegalDataFormat("x")));
        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        ad.received(&data_msg(10, 1, 1, true), &mut sink);
        assert_eq!(sink.s9, vec![7]);
    }

    #[test]
    fn entity_listener_secs2_error_no_s9f7_when_disabled() {
        let ad = EntityEventAdapter::new();
        ad.set_reply_s9fy(false);
        ad.add_message_receive_listener(1, 1, |_| Err(secs2::Error::IllegalDataFormat("x")));
        let mut sink = Rec {
            device: 10,
            session: 10,
            ..Default::default()
        };
        ad.received(&data_msg(10, 1, 1, true), &mut sink);
        assert!(sink.s9.is_empty());
    }

    #[test]
    fn entity_s9_mhead_body() {
        let h = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let body = s9_mhead_body(&h).unwrap();
        for (i, b) in h.iter().enumerate() {
            assert_eq!(body.get_byte_at(&[i]).unwrap(), *b);
        }
        assert_eq!(body.size(), 10);
    }

    #[test]
    fn entity_device_id_fallback_session() {
        // HSMS 的 Device-ID 即 session；用近似 HSMS 报文测纯辅助
        // HSMS Device-ID is session; test pure helper with a mock-ish HSMS msg
        let m = data_msg(10, 1, 1, false);
        assert!(equals_device_id_or_session_id(&m, 10, 99));
        assert!(!equals_device_id_or_session_id(&m, 11, 10));
        // 两侧都为负 → false / both negative → false
        assert!(!equals_device_id_or_session_id(&m, -1, -1));
    }

    #[test]
    fn entity_state_change_listener() {
        let ad = EntityEventAdapter::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let h = Arc::clone(&hits);
        ad.add_communicatable_state_change_listener(move |c| {
            if c {
                h.fetch_add(1, Ordering::SeqCst);
            }
        });
        ad.changed(true);
        ad.changed(false);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }
}
