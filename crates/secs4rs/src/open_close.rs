//! 打开/关闭生命周期。
//! Open/close lifecycle.

/// 通信器打开/关闭契约。
/// Communicator open/close contract.
///
/// `is_open` ≡ 已打开且未关闭 / opened ∧ ¬closed.
pub trait OpenAndCloseable {
    /// 打开通信器（已打开或已关闭则返回错误）。
    /// Open the communicator (error if already opened or closed).
    fn open(&self) -> Result<(), OpenCloseError>;

    /// 已打开且尚未关闭 / Opened and not yet closed.
    fn is_open(&self) -> bool;

    /// 已关闭 / Closed.
    fn is_closed(&self) -> bool;

    /// 关闭（幂等）/ Close (idempotent).
    fn close(&self);
}

/// 可区分的打开/关闭失败。
/// Distinguishable open/close failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenCloseError {
    /// 已经打开 / Already opened.
    AlreadyOpened,
    /// 已经关闭 / Already closed.
    AlreadyClosed,
    /// 打开过程中的协议/传输失败 / Protocol or transport failure during open.
    Failed,
}

impl std::fmt::Display for OpenCloseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyOpened => write!(f, "already opened"),
            Self::AlreadyClosed => write!(f, "already closed"),
            Self::Failed => write!(f, "open failed"),
        }
    }
}

impl std::error::Error for OpenCloseError {}

/// 共享的 opened/closed 标志。
/// Shared opened/closed flags.
#[derive(Debug, Default)]
pub struct OpenCloseState {
    opened: std::sync::atomic::AtomicBool,
    closed: std::sync::atomic::AtomicBool,
}

impl OpenCloseState {
    pub fn new() -> Self {
        Self {
            opened: std::sync::atomic::AtomicBool::new(false),
            closed: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// 标记为已打开；若已打开或已关闭则返回错误。
    /// Mark opened; error if already opened or closed.
    pub fn mark_open(&self) -> Result<(), OpenCloseError> {
        use std::sync::atomic::Ordering::SeqCst;
        if self.closed.load(SeqCst) {
            return Err(OpenCloseError::AlreadyClosed);
        }
        if self
            .opened
            .compare_exchange(false, true, SeqCst, SeqCst)
            .is_err()
        {
            return Err(OpenCloseError::AlreadyOpened);
        }
        Ok(())
    }

    /// 标记为已关闭（幂等）/ Mark closed (idempotent).
    pub fn mark_closed(&self) {
        use std::sync::atomic::Ordering::SeqCst;
        self.closed.store(true, SeqCst);
    }

    pub fn is_open(&self) -> bool {
        use std::sync::atomic::Ordering::SeqCst;
        self.opened.load(SeqCst) && !self.closed.load(SeqCst)
    }

    pub fn is_closed(&self) -> bool {
        use std::sync::atomic::Ordering::SeqCst;
        self.closed.load(SeqCst)
    }

    pub fn is_opened_flag(&self) -> bool {
        use std::sync::atomic::Ordering::SeqCst;
        self.opened.load(SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_close_state_parity() {
        let s = OpenCloseState::new();
        assert!(!s.is_open());
        assert!(!s.is_closed());
        s.mark_open().unwrap();
        assert!(s.is_open());
        assert_eq!(s.mark_open(), Err(OpenCloseError::AlreadyOpened));
        s.mark_closed();
        assert!(s.is_closed());
        assert!(!s.is_open());
        assert_eq!(s.mark_open(), Err(OpenCloseError::AlreadyClosed));
    }
}
