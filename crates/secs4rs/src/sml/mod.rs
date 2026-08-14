//! SML 报文与数据项解析（最小覆盖）。
//! SML message / data-item parsing (minimal coverage).
//!
//! 解析报文头与可选体；不是完整 SML 文法。
//! Parses the message header plus optional body; not a full SML grammar.

mod error;
mod parse;

pub use error::{Error, Result};
pub use parse::SmlMessage;
