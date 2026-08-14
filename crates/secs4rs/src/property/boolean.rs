//! 布尔响应式属性（协议路径核心）。
//! Boolean reactive property (protocol-path core).

use std::time::Duration;

use super::cell::{ListenerId, Property, WaitTimeout};
use super::timeout::{TimeUnit, TimeoutAndUnit};

/// 带 get/set/wait 的布尔属性 / Boolean property with get/set/wait.
#[derive(Clone)]
pub struct BooleanProperty {
    inner: Property<bool>,
}

impl BooleanProperty {
    /// 以初值构造 / Construct with initial value.
    pub fn new(initial: bool) -> Self {
        Self {
            inner: Property::new(initial),
        }
    }

    /// 当前布尔值 / Current boolean value.
    pub fn boolean_value(&self) -> bool {
        self.inner.get()
    }

    /// 设值 / Set value.
    pub fn set(&self, value: bool) {
        self.inner.set(value);
    }

    /// 置为 true / Set to true.
    pub fn set_true(&self) {
        self.set(true);
    }

    /// 置为 false / Set to false.
    pub fn set_false(&self) {
        self.set(false);
    }

    /// 阻塞直到值等于 `condition` / Block until value equals `condition`.
    pub fn wait_until(&self, condition: bool) {
        self.inner.wait_until(|v| *v == condition);
    }

    /// 等到值为 true / Wait until value is true.
    pub fn wait_until_true(&self) {
        self.wait_until(true);
    }

    /// 等到值为 false / Wait until value is false.
    pub fn wait_until_false(&self) {
        self.wait_until(false);
    }

    /// 限时等到值等于 `condition` / Timed wait until value equals `condition`.
    pub fn wait_until_timeout(
        &self,
        condition: bool,
        timeout: i64,
        unit: TimeUnit,
    ) -> Result<(), WaitTimeout> {
        let dur = unit.to_std_duration(timeout);
        self.inner
            .wait_until_timeout(|v| *v == condition, dur)
    }

    /// 限时等到 true / Timed wait until true.
    pub fn wait_until_true_timeout(
        &self,
        timeout: i64,
        unit: TimeUnit,
    ) -> Result<(), WaitTimeout> {
        self.wait_until_timeout(true, timeout, unit)
    }

    /// 限时等到 false / Timed wait until false.
    pub fn wait_until_false_timeout(
        &self,
        timeout: i64,
        unit: TimeUnit,
    ) -> Result<(), WaitTimeout> {
        self.wait_until_timeout(false, timeout, unit)
    }

    /// 用 [`TimeoutAndUnit`] 限时等待 / Timed wait using a [`TimeoutAndUnit`].
    pub fn wait_until_with_timeout_and_unit(
        &self,
        condition: bool,
        t: TimeoutAndUnit,
    ) -> Result<(), WaitTimeout> {
        self.wait_until_timeout(condition, t.timeout(), t.unit())
    }

    /// 便捷：用 [`Duration`] 等到 true / Convenience: wait true for a [`Duration`].
    pub fn wait_until_true_duration(&self, timeout: Duration) -> Result<(), WaitTimeout> {
        self.inner.wait_until_timeout(|v| *v, timeout)
    }

    pub fn add_change_listener<F>(&self, listener: F) -> ListenerId
    where
        F: Fn(&bool) + Send + Sync + 'static,
    {
        self.inner.add_change_listener(listener)
    }

    pub fn remove_change_listener(&self, id: ListenerId) -> bool {
        self.inner.remove_change_listener(id)
    }

    pub fn as_property(&self) -> &Property<bool> {
        &self.inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn boolean_property_basic() {
        let p = BooleanProperty::new(false);
        assert!(!p.boolean_value());
        p.set_true();
        assert!(p.boolean_value());
        p.wait_until_true(); // 已是 true → 立即返回 / already true → return immediately
    }

    #[test]
    fn boolean_wait_until_true_threaded() {
        let p = BooleanProperty::new(false);
        let p2 = p.clone();
        let th = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            p2.set_true();
        });
        p.wait_until_true();
        assert!(p.boolean_value());
        th.join().unwrap();
    }

    #[test]
    fn boolean_wait_until_true_timeout() {
        let p = BooleanProperty::new(false);
        let r = p.wait_until_true_timeout(50, TimeUnit::Milliseconds);
        assert_eq!(r, Err(WaitTimeout));
    }
}
