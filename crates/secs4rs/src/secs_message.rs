//! SECS 报文根契约。
//! SECS message root contract.

use crate::secs2::Secs2;

/// HSMS / SECS-I 共用的最小报文面。
/// Minimal SECS message surface shared by HSMS / SECS-I.
pub trait SecsMessage {
    /// Stream 号（数据报文）；控制报文常为 -1。
    /// Stream number (data messages); control → often -1.
    fn get_stream(&self) -> i32;

    /// Function 号（数据报文）；控制报文常为 -1。
    /// Function number (data messages); control → often -1.
    fn get_function(&self) -> i32;

    /// W-bit（需要应答）/ W-bit (reply expected).
    fn wbit(&self) -> bool;

    /// SECS-II 体 / SECS-II body.
    fn secs2(&self) -> &Secs2;

    /// Device-ID（HSMS-SS 与 session 相同）。
    /// Device-ID (HSMS-SS: same as session).
    fn device_id(&self) -> i32;

    /// Session-ID / Session-ID.
    fn session_id(&self) -> i32;

    /// 10 字节头 / 10-byte header.
    fn header10_bytes(&self) -> [u8; 10];
}
