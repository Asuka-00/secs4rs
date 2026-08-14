//! 映射响应式属性（含 containsKey 计算）。
//! Map reactive property (with containsKey compute).

use std::collections::HashMap;
use std::hash::Hash;

use super::boolean::BooleanProperty;
use super::cell::{ListenerId, Property};
use super::integer::IntegerProperty;

/// 映射属性 / Map property.
#[derive(Clone)]
pub struct MapProperty<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Clone + PartialEq + Send + 'static,
{
    inner: Property<HashMap<K, V>>,
}

impl<K, V> MapProperty<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Clone + PartialEq + Send + 'static,
{
    /// 构造空映射 / Construct an empty map.
    pub fn new() -> Self {
        Self {
            inner: Property::new(HashMap::new()),
        }
    }

    /// 元素个数 / Element count.
    pub fn count(&self) -> usize {
        self.inner.get().len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.get().is_empty()
    }

    /// 快照 / Snapshot.
    pub fn to_map(&self) -> HashMap<K, V> {
        self.inner.get()
    }

    /// 是否包含该键 / Whether the map contains `key`.
    pub fn contains_key(&self, key: &K) -> bool {
        self.inner.get().contains_key(key)
    }

    /// 按键取值（克隆） / Get a clone of the value for `key`.
    pub fn get(&self, key: &K) -> Option<V> {
        self.inner.get().get(key).cloned()
    }

    /// 插入或覆盖；键新增或值变化时通知。
    /// Insert or replace; notifies when the key is new or the value changes.
    pub fn insert(&self, key: K, value: V) {
        let mut m = self.inner.get();
        let changed = match m.get(&key) {
            Some(old) => old != &value,
            None => true,
        };
        if changed {
            m.insert(key, value);
            self.inner.set(m);
        }
    }

    /// 按键移除；返回是否已移除 / Remove by key; returns whether removed.
    pub fn remove(&self, key: &K) -> bool {
        let mut m = self.inner.get();
        if m.remove(key).is_some() {
            self.inner.set(m);
            true
        } else {
            false
        }
    }

    /// 清空 / Clear.
    pub fn clear(&self) {
        if !self.is_empty() {
            self.inner.set(HashMap::new());
        }
    }

    pub fn add_change_listener<F>(&self, listener: F) -> ListenerId
    where
        F: Fn(&HashMap<K, V>) + Send + Sync + 'static,
    {
        self.inner.add_change_listener(listener)
    }

    pub fn remove_change_listener(&self, id: ListenerId) -> bool {
        self.inner.remove_change_listener(id)
    }

    /// 实时布尔：是否包含该键 / Live whether the map contains `key`.
    pub fn compute_contains_key(&self, key: K) -> BooleanProperty
    where
        K: Sync,
    {
        let bp = BooleanProperty::new(self.contains_key(&key));
        let bp2 = bp.clone();
        self.add_change_listener(move |m| bp2.set(m.contains_key(&key)));
        bp
    }

    /// 实时整数：映射大小 / Live integer bound to map size.
    pub fn compute_size(&self) -> IntegerProperty {
        let n = IntegerProperty::new(self.count() as i32);
        let n2 = n.clone();
        self.add_change_listener(move |m| n2.set(m.len() as i32));
        n
    }

    /// 实时是否为空 / Live whether empty.
    pub fn compute_is_empty(&self) -> BooleanProperty {
        let bp = BooleanProperty::new(self.is_empty());
        let bp2 = bp.clone();
        self.add_change_listener(move |m| bp2.set(m.is_empty()));
        bp
    }
}

impl<K, V> Default for MapProperty<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Clone + PartialEq + Send + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_compute_contains_key_reactive() {
        let mp: MapProperty<String, i32> = MapProperty::new();
        let has_k = mp.compute_contains_key("k".into());
        assert!(!has_k.boolean_value());
        mp.insert("k".into(), 1);
        assert!(has_k.boolean_value());
        mp.remove(&"k".into());
        assert!(!has_k.boolean_value());
    }

    #[test]
    fn map_insert_get_size() {
        let mp: MapProperty<String, i32> = MapProperty::new();
        assert!(mp.is_empty());
        mp.insert("a".into(), 1);
        mp.insert("b".into(), 2);
        assert_eq!(mp.count(), 2);
        assert_eq!(mp.get(&"a".into()), Some(1));
        let size = mp.compute_size();
        assert_eq!(size.int_value(), 2);
        mp.insert("a".into(), 1); // 未变化 → 不通知（size 仍为 2） / no change → no notify (size still 2)
        assert_eq!(size.int_value(), 2);
        mp.insert("a".into(), 9);
        assert_eq!(mp.get(&"a".into()), Some(9));
    }
}
