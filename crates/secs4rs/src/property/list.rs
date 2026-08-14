//! 列表响应式属性（含 size/contains 计算）。
//! List reactive property (with size/contains compute).

use std::time::Duration;

use super::boolean::BooleanProperty;
use super::cell::{ListenerId, Property, WaitTimeout};
use super::integer::IntegerProperty;
use super::timeout::TimeUnit;

/// 列表属性。
/// List property.
///
/// 变更（`add` / `clear` / …）替换内部 `Vec`，使监听器与等待者
/// 观察到与原地集合修改相同的通知语义。
/// Mutation (`add` / `clear` / …) replaces the inner `Vec` so change listeners
/// and waiters observe the same notify semantics as in-place collection mutates.
#[derive(Clone)]
pub struct ListProperty<T>
where
    T: Clone + PartialEq + Send + 'static,
{
    inner: Property<Vec<T>>,
}

impl<T> ListProperty<T>
where
    T: Clone + PartialEq + Send + 'static,
{
    /// 构造空列表 / Construct an empty list.
    pub fn new() -> Self {
        Self {
            inner: Property::new(Vec::new()),
        }
    }

    /// 以初值构造 / Construct with initial elements.
    pub fn with_initial(initial: impl IntoIterator<Item = T>) -> Self {
        Self {
            inner: Property::new(initial.into_iter().collect()),
        }
    }

    /// 元素个数 / Element count.
    pub fn count(&self) -> usize {
        self.inner.get().len()
    }

    /// 是否为空 / Whether empty.
    pub fn is_empty(&self) -> bool {
        self.inner.get().is_empty()
    }

    /// 列表快照 / Snapshot of the list.
    pub fn to_vec(&self) -> Vec<T> {
        self.inner.get()
    }

    /// 按下标取元素（克隆） / Element at index (clones).
    pub fn get(&self, index: usize) -> Option<T> {
        self.inner.get().get(index).cloned()
    }

    /// 是否包含该元素 / Whether the list contains `item`.
    pub fn contains(&self, item: &T) -> bool {
        self.inner.get().iter().any(|e| e == item)
    }

    /// 追加元素（列表增长 → 总会通知） / Append item (list always grows → always notifies).
    pub fn add(&self, item: T) {
        let mut v = self.inner.get();
        v.push(item);
        self.inner.set(v);
    }

    /// 清空；仅原先非空时通知 / Clear; notifies only if was non-empty.
    pub fn clear(&self) {
        if !self.is_empty() {
            self.inner.set(Vec::new());
        }
    }

    /// 移除首个匹配；返回是否已移除 / Remove first match; returns whether removed.
    pub fn remove(&self, item: &T) -> bool {
        let mut v = self.inner.get();
        if let Some(i) = v.iter().position(|e| e == item) {
            v.remove(i);
            self.inner.set(v);
            true
        } else {
            false
        }
    }

    /// 等到非空 / Wait until not empty.
    pub fn wait_until_is_not_empty(&self) {
        self.inner.wait_until(|v| !v.is_empty());
    }

    /// 限时等到非空 / Timed wait until not empty.
    pub fn wait_until_is_not_empty_timeout(
        &self,
        timeout: i64,
        unit: TimeUnit,
    ) -> Result<(), WaitTimeout> {
        self.inner
            .wait_until_timeout(|v| !v.is_empty(), unit.to_std_duration(timeout))
    }

    /// 用 [`Duration`] 限时等到非空 / Timed wait with `Duration`.
    pub fn wait_until_is_not_empty_duration(
        &self,
        timeout: Duration,
    ) -> Result<(), WaitTimeout> {
        self.inner
            .wait_until_timeout(|v| !v.is_empty(), timeout)
    }

    /// 等到为空 / Wait until empty.
    pub fn wait_until_is_empty(&self) {
        self.inner.wait_until(|v| v.is_empty());
    }

    pub fn add_change_listener<F>(&self, listener: F) -> ListenerId
    where
        F: Fn(&Vec<T>) + Send + Sync + 'static,
    {
        self.inner.add_change_listener(listener)
    }

    pub fn remove_change_listener(&self, id: ListenerId) -> bool {
        self.inner.remove_change_listener(id)
    }

    pub fn as_property(&self) -> &Property<Vec<T>> {
        &self.inner
    }

    /// 实时整数：列表长度 / Live integer bound to list length.
    pub fn compute_size(&self) -> IntegerProperty {
        let n = IntegerProperty::new(self.count() as i32);
        let n2 = n.clone();
        self.add_change_listener(move |v| n2.set(v.len() as i32));
        n
    }

    /// 实时布尔：是否包含该元素（绑定期间克隆 item）。
    /// Live boolean; item is cloned for the bind.
    pub fn compute_contains(&self, item: T) -> BooleanProperty
    where
        T: Sync,
    {
        let bp = BooleanProperty::new(self.contains(&item));
        let bp2 = bp.clone();
        self.add_change_listener(move |v| bp2.set(v.iter().any(|e| e == &item)));
        bp
    }

    /// 实时是否为空 / Live whether empty.
    pub fn compute_is_empty(&self) -> BooleanProperty {
        let bp = BooleanProperty::new(self.is_empty());
        let bp2 = bp.clone();
        self.add_change_listener(move |v| bp2.set(v.is_empty()));
        bp
    }
}

impl<T> Default for ListProperty<T>
where
    T: Clone + PartialEq + Send + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn listproperty_ops() {
        let lp = ListProperty::new();
        lp.add("a".to_string());
        lp.add("b".to_string());
        assert_eq!(lp.count(), 2);
        assert_eq!(lp.get(0).as_deref(), Some("a"));
        assert!(lp.contains(&"b".to_string()));
    }

    #[test]
    fn collection_wait_until_is_not_empty_threaded() {
        let lp = ListProperty::new();
        let lp2 = lp.clone();
        let th = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            lp2.add(1);
        });
        lp.wait_until_is_not_empty();
        assert_eq!(lp.count(), 1);
        assert_eq!(lp.get(0), Some(1));
        th.join().unwrap();
    }

    #[test]
    fn collection_wait_until_is_not_empty_timeout() {
        let lp: ListProperty<i32> = ListProperty::new();
        let r = lp.wait_until_is_not_empty_duration(Duration::from_millis(30));
        assert_eq!(r, Err(WaitTimeout));
    }

    #[test]
    fn list_compute_size_reactive() {
        let lp: ListProperty<i32> = ListProperty::new();
        let size = lp.compute_size();
        assert_eq!(size.int_value(), 0);
        lp.add(7);
        lp.add(8);
        assert_eq!(size.int_value(), 2);
        lp.clear();
        assert_eq!(size.int_value(), 0);
    }

    #[test]
    fn list_compute_contains_reactive() {
        let lp: ListProperty<i32> = ListProperty::new();
        let has5 = lp.compute_contains(5);
        assert!(!has5.boolean_value());
        lp.add(5);
        assert!(has5.boolean_value());
        lp.remove(&5);
        assert!(!has5.boolean_value());
    }
}
