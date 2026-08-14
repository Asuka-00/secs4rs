//! GEM 会话冒烟：单条 HSMS-SS 链路上的多报文往返。
//! GEM session smoke: multi-message round-trip on one HSMS-SS link.

use crate::gem::{
    s1f1, s1f13, s1f14, s1f17, s1f18, s1f2, s2f17, s2f18, s5f1_alarm, s5f2, s6f11_empty, s6f12,
    Ackc5, Ackc6, Clock, ClockType, CommAck, GemConfig, LocalDateTime, OnlAck,
};
use crate::hsms::{HsmsCommunicateState, HsmsConnectionMode};
use crate::hsms_ss::{HsmsSsCommunicator, HsmsSsCommunicatorConfig};
use crate::secs2::Secs2;
use crate::SecsMessage;
use std::net::TcpListener;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn open_pair() -> (Arc<HsmsSsCommunicator>, Arc<HsmsSsCommunicator>) {
    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = probe.local_addr().unwrap();
    drop(probe);

    let p_cfg = HsmsSsCommunicatorConfig::new();
    p_cfg.set_session_id(10).unwrap();
    p_cfg.set_connection_mode(HsmsConnectionMode::Passive);
    p_cfg.set_socket_address(addr);
    p_cfg.timeout().set_t7(5.0);
    let passive = Arc::new(HsmsSsCommunicator::new_instance(p_cfg));

    let a_cfg = HsmsSsCommunicatorConfig::new();
    a_cfg.set_session_id(10).unwrap();
    a_cfg.set_connection_mode(HsmsConnectionMode::Active);
    a_cfg.set_socket_address(addr);
    a_cfg.timeout().set_t3(5.0);
    a_cfg.timeout().set_t6(5.0);
    let active = Arc::new(HsmsSsCommunicator::new_instance(a_cfg));

    let p_arc = Arc::clone(&passive);
    let p = thread::spawn(move || p_arc.open_passive().unwrap());
    let deadline = std::time::Instant::now() + Duration::from_secs(2);
    while !passive.is_open() {
        assert!(std::time::Instant::now() < deadline);
        thread::sleep(Duration::from_millis(5));
    }
    active.open_active().unwrap();
    p.join().unwrap();
    assert_eq!(
        active.hsms_communicate_state(),
        HsmsCommunicateState::Selected
    );
    (active, passive)
}

/// 单链路 S1/S2/S5/S6 顺序往返 / Sequential S1/S2/S5/S6 on one TCP link.
#[test]
fn gem_session_smoke() {
    let (host, equip) = open_pair();

    let eq = Arc::clone(&equip);
    let worker = thread::spawn(move || {
        let pcfg = GemConfig::new();
        pcfg.set_is_equip(true);
        pcfg.set_mdln("EQ-SMOKE");
        pcfg.set_softrev("0.1");
        pcfg.set_clock_type(ClockType::A16);
        let clock = Clock::from_local(LocalDateTime {
            year: 2026,
            month: 8,
            day: 5,
            hour: 10,
            minute: 20,
            second: 30,
            hundredths: 40,
        });

        let m = eq.take_data_message().unwrap();
        assert_eq!((m.get_stream(), m.get_function()), (1, 13));
        assert!(s1f14(&eq, &m, &pcfg, CommAck::Ok).unwrap());

        let m = eq.take_data_message().unwrap();
        assert_eq!((m.get_stream(), m.get_function()), (1, 17));
        assert!(s1f18(&eq, &m, OnlAck::Ok).unwrap());

        let m = eq.take_data_message().unwrap();
        assert_eq!((m.get_stream(), m.get_function()), (1, 1));
        assert!(s1f2(&eq, &m, &pcfg).unwrap());

        let m = eq.take_data_message().unwrap();
        assert_eq!((m.get_stream(), m.get_function()), (2, 17));
        assert!(s2f18(&eq, &m, &pcfg, &clock).unwrap());

        let m = eq.take_data_message().unwrap();
        assert_eq!((m.get_stream(), m.get_function()), (6, 11));
        assert!(s6f12(&eq, &m, Ackc6::Ok).unwrap());

        let m = eq.take_data_message().unwrap();
        assert_eq!((m.get_stream(), m.get_function()), (5, 1));
        assert!(s5f2(&eq, &m, Ackc5::Ok).unwrap());
    });

    let hcfg = GemConfig::new();
    assert_eq!(s1f13(&host, &hcfg).unwrap(), CommAck::Ok);
    assert_eq!(s1f17(&host).unwrap(), OnlAck::Ok);

    let s1f2 = s1f1(&host).unwrap().expect("S1F2");
    assert_eq!(s1f2.get_function(), 2);
    assert_eq!(s1f2.secs2().get_ascii_at(&[0]).unwrap(), "EQ-SMOKE");
    assert_eq!(s1f2.secs2().get_ascii_at(&[1]).unwrap(), "0.1");

    let clock = s2f17(&host).unwrap();
    assert_eq!(clock.to_local_date_time().year, 2026);
    assert_eq!(clock.to_local_date_time().minute, 20);

    let ack6 = s6f11_empty(
        &host,
        Secs2::uint4([1]).unwrap(),
        Secs2::uint2([100]).unwrap(),
    )
    .unwrap();
    assert_eq!(ack6, Ackc6::Ok);

    let ack5 = s5f1_alarm(&host, 0x81, 1001, "SMOKE").unwrap();
    assert_eq!(ack5, Ackc5::Ok);

    worker.join().unwrap();
    host.close();
    equip.close();
}
