//! GEM 确认码（字节 → SECS-II Binary）。
//! GEM acknowledge codes (byte → SECS-II Binary).

use crate::secs2::Secs2;

/// 为 ACK 码构建单字节 SECS-II `Binary`。 / Build `Binary` single-byte SECS-II for an ACK code.
fn bin(code: u8) -> Secs2 {
    Secs2::binary([code]).expect("single-byte binary")
}

macro_rules! gem_ack {
    (
        $(#[$meta:meta])*
        $name:ident {
            $($variant:ident = $code:expr),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant,)+
            /// 未知 / 未定义码的哨兵（`0xFF` 或不匹配）。
            /// Sentinel for unknown / undefined codes (`0xFF` or unmatched).
            Undefined,
        }

        impl $name {
            /// 原始字节码。 / Raw byte code.
            pub const fn code(self) -> u8 {
                match self {
                    $(Self::$variant => $code,)+
                    Self::Undefined => 0xFF,
                }
            }

            /// SECS-II Binary 表示。 / SECS-II Binary representation.
            pub fn secs2(self) -> Secs2 {
                bin(self.code())
            }

            /// 按码查找；未知 → `Undefined`。 / Lookup by code; unknown → `Undefined`.
            pub const fn from_code(b: u8) -> Self {
                match b {
                    $($code => Self::$variant,)+
                    _ => Self::Undefined,
                }
            }

            /// 从 SECS-II Binary 首字节查找。 / Lookup from SECS-II Binary first byte.
            pub fn from_secs2(value: &Secs2) -> crate::secs2::Result<Self> {
                Ok(Self::from_code(value.get_byte_at(&[0])?))
            }
        }
    };
}

gem_ack! {
    /// COMMACK — S1F14 建立通信。 / COMMACK — S1F14 establish communications.
    CommAck {
        Ok = 0x00,
        Denied = 0x01,
    }
}

gem_ack! {
    /// ONLACK — S1F18 联机请求。 / ONLACK — S1F18 online request.
    OnlAck {
        Ok = 0x00,
    }
}

gem_ack! {
    /// OFLACK — S1F16 脱机请求。 / OFLACK — S1F16 offline request.
    OflAck {
        Ok = 0x00,
    }
}

gem_ack! {
    /// TIACK — S2F32 日期/时间设置。 / TIACK — S2F32 date/time set.
    TiAck {
        Ok = 0x00,
        NotDone = 0x01,
    }
}

gem_ack! {
    /// ACKC3 — S3 物料状态。 / ACKC3 — S3 material status.
    Ackc3 {
        Ok = 0x00,
    }
}

gem_ack! {
    /// ACKC5 — S5 报警。 / ACKC5 — S5 alarm.
    Ackc5 {
        Ok = 0x00,
    }
}

gem_ack! {
    /// ACKC6 — S6 数据采集。 / ACKC6 — S6 data collection.
    Ackc6 {
        Ok = 0x00,
    }
}

gem_ack! {
    /// ACKC7 — S7 工艺程序。 / ACKC7 — S7 process program.
    Ackc7 {
        Accepted = 0x00,
        PermissionNotGranted = 0x01,
        LengthError = 0x02,
        MatrixOverflow = 0x03,
        PpidNotFound = 0x04,
        UnsupportedMode = 0x05,
        OtherError = 0x06,
    }
}

gem_ack! {
    /// ACKC10 — S10 终端服务。 / ACKC10 — S10 terminal services.
    Ackc10 {
        AcceptedForDisplay = 0x00,
        MessageWillNotBeDisplayed = 0x01,
        TerminalNotAvailable = 0x02,
    }
}

gem_ack! {
    /// HCACK — 主机命令。 / HCACK — host command.
    HcAck {
        Ok = 0x00,
        InvalidCommand = 0x01,
        CannotDoNow = 0x02,
        ParameterError = 0x03,
        InitiatedForAsynchronousCompletion = 0x04,
        RejectedAlreadyInDesiredCondition = 0x05,
        InvalidObject = 0x06,
    }
}

gem_ack! {
    /// GRANT — 多块询问许可。 / GRANT — multi-block inquire grant.
    Grant {
        Ok = 0x00,
        Busy = 0x01,
    }
}

gem_ack! {
    /// GRANT6 — S6 多块许可。 / GRANT6 — S6 multi-block grant.
    Grant6 {
        Ok = 0x00,
        Busy = 0x01,
        NotInterested = 0x02,
    }
}

gem_ack! {
    /// CMDA — 远程命令。 / CMDA — remote command.
    Cmda {
        Ok = 0x00,
        CommandDoesNotExist = 0x01,
        NotNow = 0x02,
    }
}

gem_ack! {
    /// DRACK — 定义报告。 / DRACK — define report.
    Drack {
        Ok = 0x00,
        OutOfSpace = 0x01,
        InvalidFormat = 0x02,
        OneOrMoreRptidAlreadyDefined = 0x03,
        OneOrMoreInvalidVid = 0x04,
    }
}

gem_ack! {
    /// ERACK — 启用/禁用事件报告。 / ERACK — enable/disable event report.
    Erack {
        Ok = 0x00,
        Denied = 0x01,
    }
}

gem_ack! {
    /// LRACK — 链接事件报告。 / LRACK — link event report.
    Lrack {
        Ok = 0x00,
        OutOfSpace = 0x01,
        InvalidFormat = 0x02,
        OneOrMoreCeidLinksAlreadyDefined = 0x03,
        OneOrMoreCeidInvalid = 0x04,
        OneOrMoreRptidInvalid = 0x05,
    }
}

/// CEED — 采集事件启用/禁用（BOOLEAN，不是字节 ACK）。
/// CEED — collection event enable/disable (BOOLEAN, not a byte ACK).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ceed {
    Enable,
    Disable,
}

impl Ceed {
    pub fn secs2(self) -> Secs2 {
        let v = matches!(self, Self::Enable);
        Secs2::bool_values([v]).expect("boolean")
    }

    pub fn from_secs2(value: &Secs2) -> crate::secs2::Result<Self> {
        Ok(if value.get_boolean_at(&[0])? {
            Self::Enable
        } else {
            Self::Disable
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commack_codes_and_roundtrip() {
        assert_eq!(CommAck::Ok.code(), 0x00);
        assert_eq!(CommAck::Denied.code(), 0x01);
        assert_eq!(CommAck::Undefined.code(), 0xFF);
        assert_eq!(CommAck::from_code(0x00), CommAck::Ok);
        assert_eq!(CommAck::from_code(0x01), CommAck::Denied);
        assert_eq!(CommAck::from_code(0x99), CommAck::Undefined);
        assert_eq!(CommAck::from_code(0xFF), CommAck::Undefined);

        let s = CommAck::Denied.secs2();
        assert_eq!(s.get_byte_at(&[0]).unwrap(), 0x01);
        assert_eq!(CommAck::from_secs2(&s).unwrap(), CommAck::Denied);
    }

    #[test]
    fn onlack_oflack_ok_only() {
        assert_eq!(OnlAck::Ok.code(), 0);
        assert_eq!(OflAck::Ok.code(), 0);
        assert_eq!(OnlAck::from_code(1), OnlAck::Undefined);
        assert_eq!(OflAck::from_code(0), OflAck::Ok);
    }

    #[test]
    fn hcack_full_set() {
        assert_eq!(HcAck::InvalidCommand.code(), 1);
        assert_eq!(HcAck::CannotDoNow.code(), 2);
        assert_eq!(HcAck::ParameterError.code(), 3);
        assert_eq!(HcAck::InitiatedForAsynchronousCompletion.code(), 4);
        assert_eq!(HcAck::RejectedAlreadyInDesiredCondition.code(), 5);
        assert_eq!(HcAck::InvalidObject.code(), 6);
        assert_eq!(HcAck::from_code(6), HcAck::InvalidObject);
        assert_eq!(HcAck::from_code(7), HcAck::Undefined);
    }

    #[test]
    fn ackc7_ackc10_grant() {
        assert_eq!(Ackc7::PpidNotFound.code(), 4);
        assert_eq!(Ackc7::from_code(4), Ackc7::PpidNotFound);
        assert_eq!(Ackc10::TerminalNotAvailable.code(), 2);
        assert_eq!(Grant::Busy.code(), 1);
        assert_eq!(Grant6::NotInterested.code(), 2);
        assert_eq!(TiAck::NotDone.code(), 1);
    }

    #[test]
    fn drack_erack_lrack_cmda() {
        assert_eq!(Drack::OneOrMoreInvalidVid.code(), 4);
        assert_eq!(Erack::Denied.code(), 1);
        assert_eq!(Lrack::OneOrMoreRptidInvalid.code(), 5);
        assert_eq!(Cmda::NotNow.code(), 2);
        let s = Erack::Denied.secs2();
        assert_eq!(Erack::from_secs2(&s).unwrap(), Erack::Denied);
    }

    #[test]
    fn ceed_boolean() {
        let e = Ceed::Enable.secs2();
        assert!(e.get_boolean_at(&[0]).unwrap());
        assert_eq!(Ceed::from_secs2(&e).unwrap(), Ceed::Enable);
        let d = Ceed::Disable.secs2();
        assert!(!d.get_boolean_at(&[0]).unwrap());
        assert_eq!(Ceed::from_secs2(&d).unwrap(), Ceed::Disable);
    }

    #[test]
    fn binary_wire_true_ff_not_ack() {
        // ACK 用 Binary(code)；与 BOOLEAN TRUE=0xFF 无关。
        // ACK uses Binary(code); unrelated to BOOLEAN TRUE=0xFF.
        let s = CommAck::Ok.secs2();
        assert_eq!(s.get_byte_at(&[0]).unwrap(), 0x00);
    }
}
