//! 最小 GEM 配置（MDLN / SOFTREV / Equip / Clock 类型）。
//! Minimal GEM configuration (MDLN / SOFTREV / Equip / Clock type).

use std::sync::Mutex;

use super::clock::ClockType;

/// S1F2 / S1F13 / S1F14 的 MDLN·SOFTREV 与 S2F18/31 Clock 所用 GEM 配置。
/// GEM config used by S1F2 / S1F13 / S1F14 MDLN·SOFTREV and S2F18/31 Clock.
#[derive(Debug)]
pub struct GemConfig {
    mdln: Mutex<String>,
    softrev: Mutex<String>,
    /// Equip 角色 → 非空 MDLN/SOFTREV 列表；Host → 空 L。
    /// Equip role → non-empty MDLN/SOFTREV list; Host → empty L.
    is_equip: Mutex<bool>,
    clock_type: Mutex<ClockType>,
}

impl Default for GemConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl GemConfig {
    /// 默认：mdln/softrev 空，is_equip=false（Host），Clock A16。
    /// Defaults: mdln/softrev empty, is_equip=false (Host), Clock A16.
    pub fn new() -> Self {
        Self {
            mdln: Mutex::new(String::new()),
            softrev: Mutex::new(String::new()),
            is_equip: Mutex::new(false),
            clock_type: Mutex::new(ClockType::A16),
        }
    }

    pub fn set_mdln(&self, s: impl Into<String>) {
        *self.mdln.lock().expect("mdln") = s.into();
    }

    pub fn mdln(&self) -> String {
        self.mdln.lock().expect("mdln").clone()
    }

    pub fn set_softrev(&self, s: impl Into<String>) {
        *self.softrev.lock().expect("softrev") = s.into();
    }

    pub fn softrev(&self) -> String {
        self.softrev.lock().expect("softrev").clone()
    }

    pub fn set_is_equip(&self, equip: bool) {
        *self.is_equip.lock().expect("is_equip") = equip;
    }

    pub fn is_equip(&self) -> bool {
        *self.is_equip.lock().expect("is_equip")
    }

    pub fn set_clock_type(&self, t: ClockType) {
        *self.clock_type.lock().expect("clock_type") = t;
    }

    pub fn clock_type(&self) -> ClockType {
        *self.clock_type.lock().expect("clock_type")
    }

    /// Equip：`L <A mdln> <A softrev>`；Host：空 `L`。
    /// Equip: `L <A mdln> <A softrev>`; Host: empty `L`.
    pub fn mdln_softrev(&self) -> crate::secs2::Result<crate::secs2::Secs2> {
        if self.is_equip() {
            let mdln = crate::secs2::Secs2::ascii(self.mdln())?;
            let soft = crate::secs2::Secs2::ascii(self.softrev())?;
            crate::secs2::Secs2::list([mdln, soft])
        } else {
            Ok(crate::secs2::Secs2::list_empty())
        }
    }

    /// 按配置类型编码 Clock。 / Encode Clock per configured type.
    pub fn clock_secs2(&self, clock: &super::clock::Clock) -> crate::secs2::Result<crate::secs2::Secs2> {
        clock.to_secs2(self.clock_type())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gem_config_mdln_softrev_host_empty() {
        let c = GemConfig::new();
        c.set_mdln("EQ");
        c.set_softrev("1.0");
        // Host 默认 / Host default
        assert_eq!(c.mdln_softrev().unwrap().size(), 0);
    }

    #[test]
    fn gem_config_mdln_softrev_equip_list() {
        let c = GemConfig::new();
        c.set_is_equip(true);
        c.set_mdln("MDL");
        c.set_softrev("REV");
        let s = c.mdln_softrev().unwrap();
        assert_eq!(s.size(), 2);
        assert_eq!(s.get_ascii_at(&[0]).unwrap(), "MDL");
        assert_eq!(s.get_ascii_at(&[1]).unwrap(), "REV");
    }
}
