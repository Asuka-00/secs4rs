//! SECS-I 错误种类。
//! SECS-I error kinds.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    HeaderByteLength,
    EmptyBlockList,
    TooBigMessageBody,
    InvalidBlocks,
    /// 长度字节不在 10..=254。 / Length byte outside 10..=254.
    IllegalLengthByte(i32),
    /// 整帧读完后 checksum 失败。 / Checksum failed after full frame read.
    ChecksumMismatch,
    /// 读过程中对端关闭。 / Peer closed during read.
    DetectTerminate,
    /// T2 超时（EOT/ACK/length）。 / T2 timeout (EOT/ACK/length).
    TimeoutT2,
    /// T1 超时（块内字符间隔）。 / T1 timeout (inter-character within block).
    TimeoutT1,
    /// T4 超时（块间：下一 ENQ）。 / T4 timeout (inter-block: next ENQ).
    TimeoutT4,
    /// 期望 ACK，收到其他字节。 / Expected ACK, got other byte.
    NotReceiveAck(u8),
    /// 期望 EOT，收到其他字节。 / Expected EOT, got other byte.
    NotReceiveEot(u8),
    /// 中间块之后，下一控制字节不是 ENQ。 / After intermediate block, next control byte was not ENQ.
    NotReceiveNextBlockEnq(u8),
    /// ENQ/EOT/ACK 重试耗尽。 / ENQ/EOT/ACK retries exhausted.
    RetryOver,
    /// Slave 让出：等待 EOT 时对端发来 ENQ。 / Slave yielded: peer ENQ arrived while waiting for EOT.
    PeerEnq,
    /// 等待应答超时 T3（W-bit）。 / T3 timeout waiting for reply (W-bit).
    TimeoutT3,
    /// Circuit / 通道已关闭。 / Circuit / channel shut down.
    ChannelShutdown,
    /// I/O 错误。 / I/O error.
    Io(String),
    /// 协议违规。 / Protocol violation.
    Protocol(&'static str),
    Secs2(crate::secs2::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HeaderByteLength => write!(f, "SECS-I header must be 10 bytes"),
            Self::EmptyBlockList => write!(f, "empty block list"),
            Self::TooBigMessageBody => write!(f, "SECS-I message body too big"),
            Self::InvalidBlocks => write!(f, "invalid SECS-I block sequence"),
            Self::IllegalLengthByte(n) => write!(f, "SECS-I illegal length byte: {n}"),
            Self::ChecksumMismatch => write!(f, "SECS-I checksum mismatch"),
            Self::DetectTerminate => write!(f, "SECS-I detect terminate"),
            Self::TimeoutT2 => write!(f, "SECS-I T2 timeout"),
            Self::TimeoutT1 => write!(f, "SECS-I T1 timeout"),
            Self::TimeoutT4 => write!(f, "SECS-I T4 timeout"),
            Self::NotReceiveAck(b) => write!(f, "SECS-I not receive ACK, got {b:#04x}"),
            Self::NotReceiveEot(b) => write!(f, "SECS-I not receive EOT, got {b:#04x}"),
            Self::NotReceiveNextBlockEnq(b) => {
                write!(f, "SECS-I not receive next-block ENQ, got {b:#04x}")
            }
            Self::RetryOver => write!(f, "SECS-I retry over"),
            Self::PeerEnq => write!(f, "SECS-I peer ENQ (slave yield)"),
            Self::TimeoutT3 => write!(f, "SECS-I T3 timeout"),
            Self::ChannelShutdown => write!(f, "SECS-I channel shutdown"),
            Self::Io(m) => write!(f, "SECS-I I/O: {m}"),
            Self::Protocol(m) => write!(f, "SECS-I: {m}"),
            Self::Secs2(e) => write!(f, "SECS-II: {e}"),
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
            Self::Io(format!("timeout: {e}"))
        } else {
            Self::Io(e.to_string())
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
