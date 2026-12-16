//! The session lock (`ext-session-lock-v1`) that `WindowKind::SessionLock`
//! windows share: one `ext_session_lock_v1` for all of them, whose state each
//! lock window reports (`gpui::session_lock`).

use std::{cell::RefCell, rc::Rc};

pub use gpui::session_lock::*;

use wayland_protocols::ext::session_lock::v1::client::ext_session_lock_v1::ExtSessionLockV1;

struct Inner {
    lock: ExtSessionLockV1,
    state: SessionLockState,
}

/// A lock, shared by the client (which receives its events) and its lock
/// windows.
#[derive(Clone)]
pub(crate) struct SharedSessionLock(Rc<RefCell<Inner>>);

impl SharedSessionLock {
    pub(crate) fn new(lock: ExtSessionLockV1) -> Self {
        Self(Rc::new(RefCell::new(Inner {
            lock,
            state: SessionLockState::Pending,
        })))
    }

    pub(crate) fn lock(&self) -> ExtSessionLockV1 {
        self.0.borrow().lock.clone()
    }

    pub(crate) fn state(&self) -> SessionLockState {
        self.0.borrow().state
    }

    /// Whether new lock windows can join this lock.
    pub(crate) fn is_live(&self) -> bool {
        matches!(
            self.state(),
            SessionLockState::Pending | SessionLockState::Locked
        )
    }

    pub(crate) fn is(&self, lock: &ExtSessionLockV1) -> bool {
        &self.0.borrow().lock == lock
    }

    /// The compositor locked the session.
    pub(crate) fn locked(&self) {
        let mut inner = self.0.borrow_mut();
        if inner.state == SessionLockState::Pending {
            inner.state = SessionLockState::Locked;
        }
    }

    /// The compositor refused or ended the lock: the client destroys it.
    pub(crate) fn finished(&self) {
        let mut inner = self.0.borrow_mut();
        if matches!(
            inner.state,
            SessionLockState::Pending | SessionLockState::Locked
        ) {
            inner.lock.destroy();
            inner.state = SessionLockState::Finished;
        }
    }

    /// Ends the lock. `unlock_and_destroy` is only allowed once locked; a
    /// pending lock is withdrawn with `destroy` instead.
    pub(crate) fn unlock(&self) {
        let mut inner = self.0.borrow_mut();
        match inner.state {
            SessionLockState::Locked => inner.lock.unlock_and_destroy(),
            SessionLockState::Pending => inner.lock.destroy(),
            SessionLockState::Finished | SessionLockState::Unlocked => return,
        }
        inner.state = SessionLockState::Unlocked;
    }
}
