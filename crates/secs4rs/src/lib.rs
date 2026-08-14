//! 惯用 Rust 实现的 SECS/GEM 协议栈，基于
//! [secs4java8](https://github.com/kenta-shimizu/secs4java8)。
//! Idiomatic Rust SECS/GEM stack based on secs4java8.
//!
//! 线字节、超时、状态机与可区分错误与上游一致；内部为惯用 Rust。
//! Wire bytes, timeouts, state machines, and distinguishable errors match
//! the upstream. Internals are idiomatic Rust.

#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]
#![allow(dead_code, unused_imports)]

pub mod gem;
pub mod hsms;
pub mod hsms_gs;
pub mod hsms_ss;
pub mod open_close;
pub mod property;
pub mod secs1;
pub mod secs1_on_tcp_ip;
pub mod secs2;
pub mod secs_message;
pub mod sml;
pub mod timeout;
pub mod util;

pub use open_close::{OpenAndCloseable, OpenCloseError, OpenCloseState};
pub use secs_message::SecsMessage;

/// crate 版本 / crate version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
