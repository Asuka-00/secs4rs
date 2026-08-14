//! HSMS 可区分错误种类。
//! HSMS distinguishable error kinds.

use std::fmt;

/// HSMS / 报文构造错误。
/// HSMS / message construction errors.
// 仅 PartialEq：`TimeoutT3.primary` 内嵌 `HsmsMessage`（Secs2 可能含浮点 → 无 Eq）。
// PartialEq only: `TimeoutT3.primary` embeds `HsmsMessage` (Secs2 may hold floats → no Eq).
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// 头不是恰好 10 字节 / Header is not exactly 10 bytes.
    HeaderByteLength,
    /// 长度字段小于 10（体 + 头）/ Length field lower than 10 (body + header).
    LengthBytesLowerThanTen,
    /// 控制报文体超过允许长度 / Control message body longer than allowed.
    ControlMessageLengthGreaterThanTen,
    /// 不完整缓冲 / 短读 / Incomplete buffer / short read.
    Truncated,
    /// SECS-II 体解析失败 / SECS-II body parse failed.
    Secs2(crate::secs2::Error),
    /// 对端关闭 / 零长度读（detect terminate）/ Socket peer closed / zero-length read (detect terminate).
    DetectTerminate,
    /// T3 数据报文应答超时（W-bit）。
    /// T3 data-message reply timeout (W-bit).
    ///
    /// 携带未应答的 primary（`SecsWaitReplyMessageException` 参考报文）。
    /// Carries the unanswered primary (`SecsWaitReplyMessageException` reference message).
    TimeoutT3 {
        /// 未收到应答的 primary DATA / Primary DATA that did not receive a reply.
        primary: super::message::HsmsMessage,
    },
    /// T6 控制事务应答超时（SELECT / LINKTEST / …）/ T6 control-transaction reply timeout (SELECT / LINKTEST / …).
    TimeoutT6,
    /// T7 未 Select（Passive 等待 SELECT.req）超时 / T7 not-selected (Passive wait for SELECT.req) timeout.
    TimeoutT7,
    /// T8 网间字符 / 不完整帧读超时 / T8 network inter-character / incomplete-frame read timeout.
    TimeoutT8,
    /// Passive 首条报文不是 SELECT.req / Passive first message was not SELECT.req.
    PassiveNotSelectRequest,
    /// 对端以 REJECT.req 应答事务 / Peer replied with REJECT.req to a transaction.
    Reject,
    /// Channel 已关闭 / Channel already shut down.
    ChannelShutdown,
    /// I/O 错误（超时、broken pipe 等）/ I/O error (timeout, broken pipe, etc.).
    Io(String),
    /// 其他 HSMS 协议错误 / Other HSMS protocol error.
    Protocol(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HeaderByteLength => write!(f, "HSMS header must be exactly 10 bytes"),
            Self::LengthBytesLowerThanTen => write!(f, "HSMS length bytes lower than ten"),
            Self::ControlMessageLengthGreaterThanTen => {
                write!(f, "HSMS control message length greater than ten")
            }
            Self::Truncated => write!(f, "HSMS wire truncated"),
            Self::Secs2(e) => write!(f, "SECS-II: {e}"),
            Self::DetectTerminate => write!(f, "HSMS detect terminate"),
            Self::TimeoutT3 { .. } => write!(f, "HSMS T3 timeout"),
            Self::TimeoutT6 => write!(f, "HSMS T6 timeout"),
            Self::TimeoutT7 => write!(f, "HSMS T7 timeout"),
            Self::TimeoutT8 => write!(f, "HSMS T8 timeout"),
            Self::PassiveNotSelectRequest => {
                write!(f, "HSMS-SS passive first message not SELECT.req")
            }
            Self::Reject => write!(f, "HSMS reject"),
            Self::ChannelShutdown => write!(f, "HSMS channel already shutdown"),
            Self::Io(m) => write!(f, "HSMS I/O: {m}"),
            Self::Protocol(m) => write!(f, "HSMS: {m}"),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        if e.kind() == std::io::ErrorKind::UnexpectedEof {
            Self::DetectTerminate
        } else if e.kind() == std::io::ErrorKind::TimedOut
            || e.kind() == std::io::ErrorKind::WouldBlock
        {
            // 在线 HSMS 读端映射为 TimeoutT8；其他调用点保持 Io。
            // Live HSMS reader maps this to TimeoutT8; other call sites keep Io.
            Self::Io(format!("timeout: {e}"))
        } else {
            Self::Io(e.to_string())
        }
    }
}

/// 将套接字读超时映射为 T8（在线 channel 组帧）/ Map socket read timeout to T8 (frame assembly on live channel).
pub fn io_timeout_as_t8(e: Error) -> Error {
    match e {
        Error::Io(ref s) if s.starts_with("timeout:") => Error::TimeoutT8,
        other => other,
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
