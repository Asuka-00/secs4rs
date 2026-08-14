//! HSMS 通信状态。
//! HSMS communicate state.

/// HSMS 链路 / Select 状态机取值 / HSMS link/Select state machine values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HsmsCommunicateState {
    /// TCP 未连接 / TCP not connected.
    #[default]
    NotConnected,
    /// 已连接但尚未 Select / Connected but not yet selected.
    NotSelected,
    /// 已 Select（可通信）/ Selected (communicatable).
    Selected,
}

impl HsmsCommunicateState {
    /// 是否允许交换 SECS 数据（仅 `SELECTED`）/ Whether SECS data exchange is allowed (`SELECTED` only).
    pub const fn communicatable(self) -> bool {
        matches!(self, Self::Selected)
    }

    /// 常量名（`ToString`）/ Constant name (`ToString`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::NotConnected => "NOT_CONNECTED",
            Self::NotSelected => "NOT_SELECTED",
            Self::Selected => "SELECTED",
        }
    }
}

impl std::fmt::Display for HsmsCommunicateState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsms_communicate_state_names() {
        assert_eq!(HsmsCommunicateState::NotConnected.name(), "NOT_CONNECTED");
        assert_eq!(HsmsCommunicateState::NotSelected.name(), "NOT_SELECTED");
        assert_eq!(HsmsCommunicateState::Selected.name(), "SELECTED");
        assert!(!HsmsCommunicateState::NotConnected.communicatable());
        assert!(!HsmsCommunicateState::NotSelected.communicatable());
        assert!(HsmsCommunicateState::Selected.communicatable());
    }
}
