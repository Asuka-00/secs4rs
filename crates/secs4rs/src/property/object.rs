//! 对象（泛型）响应式属性。
//! Object (generic) reactive property.
//!
//! get/set + 等到相等（协议/测试用的常量引用路径）。
//! get/set + wait-until-equal (constant-ref path used by protocol/tests).
//! 可空引用用 `ObjectProperty<Option<T>>`，并提供 `compute_is_null`。
//! `compute_is_null` for nullable refs → `ObjectProperty<Option<T>>`.

use std::time::Duration;

use super::boolean::BooleanProperty;
use super::cell::{ListenerId, Property, WaitTimeout};
use super::timeout::TimeUnit;

/// 对象属性。
/// Object property.
///
/// 可空引用请用 `ObjectProperty<Option<T>>`。
/// For nullable refs, use `ObjectProperty<Option<T>>`.
#[derive(Clone)]
pub struct ObjectProperty<T> {
    inner: Property<T>,
}

impl<T> ObjectProperty<T>
where
    T: Clone + PartialEq + Send + 'static,
{
    /// 以初值构造 / Construct with initial value.
    pub fn new(initial: T) -> Self {
        Self {
            inner: Property::new(initial),
        }
    }

    /// 当前值 / Current value.
    pub fn get(&self) -> T {
        self.inner.get()
    }

    /// 设值 / Set value.
    pub fn set(&self, value: T) {
        self.inner.set(value);
    }

    /// 等到值等于 `expected`（常量引用路径） / Wait until equal to `expected` (constant-ref path).
    pub fn wait_until_equal_to(&self, expected: &T) {
        self.inner.wait_until_equal_to(expected);
    }

    /// 限时等到相等（`timeout` + `TimeUnit`） / Timed equal wait (`timeout` + `TimeUnit`).
    pub fn wait_until_equal_to_timeout(
        &self,
        expected: &T,
        timeout: i64,
        unit: TimeUnit,
    ) -> Result<(), WaitTimeout> {
        self.inner
            .wait_until_equal_to_timeout(expected, unit.to_std_duration(timeout))
    }

    /// 用 [`Duration`] 限时等到相等 / Duration convenience for timed equal wait.
    pub fn wait_until_equal_to_duration(
        &self,
        expected: &T,
        timeout: Duration,
    ) -> Result<(), WaitTimeout> {
        self.inner.wait_until_equal_to_timeout(expected, timeout)
    }

    pub fn add_change_listener<F>(&self, listener: F) -> ListenerId
    where
        F: Fn(&T) + Send + Sync + 'static,
    {
        self.inner.add_change_listener(listener)
    }

    pub fn remove_change_listener(&self, id: ListenerId) -> bool {
        self.inner.remove_change_listener(id)
    }

    pub fn as_property(&self) -> &Property<T> {
        &self.inner
    }
}

impl<T> ObjectProperty<Option<T>>
where
    T: Clone + PartialEq + Send + 'static,
{
    /// 值为 `None` 时为 true / True when value is `None`.
    pub fn is_null(&self) -> bool {
        self.get().is_none()
    }

    /// 实时布尔：是否为 `None`。对象变化时更新。
    /// Live `BooleanProperty` bound to nullness; updates when the object changes.
    pub fn compute_is_null(&self) -> BooleanProperty {
        let bp = BooleanProperty::new(self.is_null());
        let bp2 = bp.clone();
        self.add_change_listener(move |v| {
            bp2.set(v.is_none());
        });
        bp
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn object_wait_until_equal_to_threaded() {
        let op = ObjectProperty::new(String::from("init"));
        let op2 = op.clone();
        let th = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            op2.set(String::from("ready"));
        });
        op.wait_until_equal_to(&String::from("ready"));
        assert_eq!(op.get(), "ready");
        th.join().unwrap();
    }

    #[test]
    fn object_compute_isnull() {
        let op: ObjectProperty<Option<String>> = ObjectProperty::new(None);
        let is_null = op.compute_is_null();
        assert!(is_null.boolean_value());
        op.set(Some(String::from("x")));
        assert!(!is_null.boolean_value());
        op.set(None);
        assert!(is_null.boolean_value());
    }
}
