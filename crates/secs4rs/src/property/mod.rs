//! 最小响应式属性核心：取值/赋值、变更监听与计算派生。
//! Minimal reactive property core: get/set, change listeners, and derived computes.
//!
//! ## 覆盖 / Covered
//! - [`Property`] 单元：get/set、变更监听、`wait_until`（含超时）
//!   [`Property`] cell: get/set, change listeners, `wait_until` (+ timeout)
//! - [`BooleanProperty`] / [`ObjectProperty`] / [`IntegerProperty`] / [`StringProperty`]
//! - [`FloatProperty`] / [`DoubleProperty`]
//! - [`ListProperty`] / [`SetProperty`] / [`MapProperty`]
//! - 计算派生：equal/gt/size/contains/sum/negate/is_null/to_upper…
//!   Compute stand-ins: equal/gt/size/contains/sum/negate/is_null/to_upper…
//! - [`TimeoutAndUnit`] / [`TimeoutProperty`]：float 秒转为毫秒
//!   [`TimeoutAndUnit`] / [`TimeoutProperty`]: float seconds → milliseconds
//!
//! ## 暂缓 / Deferred
//! 完整多操作数逻辑计算图（协议真正需要时再补）。
//! Full multi-operand logical computation graph (when the protocol needs it).

mod boolean;
mod cell;
mod float_double;
mod integer;
mod list;
mod map;
mod object;
mod set;
mod string;
mod timeout;

pub use boolean::BooleanProperty;
pub use cell::{ListenerId, Property, WaitTimeout};
pub use float_double::{DoubleProperty, FloatProperty};
pub use integer::IntegerProperty;
pub use list::ListProperty;
pub use map::MapProperty;
pub use object::ObjectProperty;
pub use set::SetProperty;
pub use string::StringProperty;
pub use timeout::{TimeUnit, TimeoutAndUnit, TimeoutProperty, TimeoutValueError};
