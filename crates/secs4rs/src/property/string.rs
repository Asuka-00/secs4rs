//! 字符串响应式属性（字符串计算路径）。
//! String reactive property (string-compute paths).
//!
//! 计算结果是实时 [`BooleanProperty`] / [`IntegerProperty`] / 派生字符串属性。
//! Compute results are live [`BooleanProperty`] / [`IntegerProperty`] / derived string props.

use super::boolean::BooleanProperty;
use super::cell::{ListenerId, Property};
use super::integer::IntegerProperty;

/// 字符串属性 / String property.
#[derive(Clone)]
pub struct StringProperty {
    inner: Property<String>,
}

impl StringProperty {
    /// 以初值构造 / Construct with initial value.
    pub fn new(initial: impl Into<String>) -> Self {
        Self {
            inner: Property::new(initial.into()),
        }
    }

    /// 当前字符串 / Current string.
    pub fn get(&self) -> String {
        self.inner.get()
    }

    /// 设值 / Set value.
    pub fn set(&self, value: impl Into<String>) {
        self.inner.set(value.into());
    }

    /// 当前值的显示形式 / Display of current value.
    pub fn to_string_value(&self) -> String {
        self.get()
    }

    pub fn add_change_listener<F>(&self, listener: F) -> ListenerId
    where
        F: Fn(&String) + Send + Sync + 'static,
    {
        self.inner.add_change_listener(listener)
    }

    pub fn remove_change_listener(&self, id: ListenerId) -> bool {
        self.inner.remove_change_listener(id)
    }

    pub fn as_property(&self) -> &Property<String> {
        &self.inner
    }

    /// 实时大写字符串 / Live uppercased string (as `StringProperty`).
    pub fn compute_to_upper_case(&self) -> StringProperty {
        let u = StringProperty::new(self.get().to_uppercase());
        let u2 = u.clone();
        self.add_change_listener(move |s| u2.set(s.to_uppercase()));
        u
    }

    /// 实时小写字符串 / Live lowercased string.
    pub fn compute_to_lower_case(&self) -> StringProperty {
        let l = StringProperty::new(self.get().to_lowercase());
        let l2 = l.clone();
        self.add_change_listener(move |s| l2.set(s.to_lowercase()));
        l
    }

    /// 实时是否包含子串 / Live whether the string contains `cs`.
    pub fn compute_contains(&self, cs: &str) -> BooleanProperty {
        let needle = cs.to_string();
        let bp = BooleanProperty::new(self.get().contains(&needle));
        let bp2 = bp.clone();
        self.add_change_listener(move |s| bp2.set(s.contains(&needle)));
        bp
    }

    /// 实时长度（Unicode 标量个数） / Live length (Unicode scalar count).
    pub fn compute_length(&self) -> IntegerProperty {
        let n = IntegerProperty::new(self.get().chars().count() as i32);
        let n2 = n.clone();
        // 长度为 Unicode 标量个数；全 ASCII 时与字节数相同。
        // Length is Unicode scalar count; equals byte length when all-ASCII.
        self.add_change_listener(move |s| n2.set(s.chars().count() as i32));
        n
    }

    /// 实时是否等于 `cs` / Live whether equal to `cs`.
    pub fn compute_is_equal_to(&self, cs: &str) -> BooleanProperty {
        let expected = cs.to_string();
        let bp = BooleanProperty::new(self.get() == expected);
        let bp2 = bp.clone();
        self.add_change_listener(move |s| bp2.set(s == &expected));
        bp
    }

    /// 实时是否为空 / Live whether empty.
    pub fn compute_is_empty(&self) -> BooleanProperty {
        let bp = BooleanProperty::new(self.get().is_empty());
        let bp2 = bp.clone();
        self.add_change_listener(move |s| bp2.set(s.is_empty()));
        bp
    }
}

impl std::fmt::Display for StringProperty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_compute() {
        let s = StringProperty::new("abc");
        assert_eq!(s.compute_to_upper_case().to_string(), "ABC");
        assert!(s.compute_contains("b").boolean_value());
        assert!(!s.compute_contains("z").boolean_value());
        assert_eq!(s.compute_length().int_value(), 3);
        // 实时大写 / live upper
        let up = s.compute_to_upper_case();
        s.set("xy");
        assert_eq!(up.to_string(), "XY");
        assert_eq!(s.compute_length().int_value(), 2);
    }

    #[test]
    fn string_compute_is_equal_to_reactive() {
        let s = StringProperty::new("foo");
        let eq = s.compute_is_equal_to("foo");
        assert!(eq.boolean_value());
        s.set("bar");
        assert!(!eq.boolean_value());
        s.set("foo");
        assert!(eq.boolean_value());
    }
}
