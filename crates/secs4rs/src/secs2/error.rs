//! SECS-II 错误种类（可区分的失败原因）。
//! SECS-II error kinds (distinguishable failure reasons).

use std::fmt;

/// SECS-II 错误。
/// SECS-II error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// 访问器请求的项类型不匹配 / Wrong item type for the requested accessor.
    IllegalDataFormat(&'static str),
    /// 下标路径或元素越界 / Index path or element out of range.
    IndexOutOfBounds,
    /// 体或元素个数超出 3 字节长度域 / Body or element count exceeds 3-byte length field.
    LengthByteOutOfRange,
    /// 解析字节不足或有尾随垃圾 / Parse ran out of bytes or trailing garbage.
    BytesParse(&'static str),
    /// 无法识别的格式码 / Format code not recognized.
    UnsupportedDataFormat,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IllegalDataFormat(m) => write!(f, "illegal data format: {m}"),
            Self::IndexOutOfBounds => write!(f, "index out of bounds"),
            Self::LengthByteOutOfRange => write!(f, "length byte out of range"),
            Self::BytesParse(m) => write!(f, "bytes parse: {m}"),
            Self::UnsupportedDataFormat => write!(f, "unsupported data format"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
