//! Locking the session (Wayland `ext-session-lock-v1`), for lock screens.
//!
//! A [`crate::WindowKind::SessionLock`] window is a lock surface on its
//! display ([`crate::WindowOptions::display_id`]). Opening the first one asks
//! the compositor to lock the session; later ones join the same lock, one per
//! display. While locked, the compositor shows only lock surfaces and sends
//! them all input. [`crate::Window::session_lock_state`] reports how the lock
//! is going; a change redraws every lock surface, so a view can read it while
//! rendering. [`crate::Window::unlock_session`] ends it, after which the app
//! closes the lock surfaces.

use thiserror::Error;

/// The state of the session lock that [`crate::WindowKind::SessionLock`]
/// windows belong to.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SessionLockState {
    /// Requested; the compositor hasn't confirmed it yet.
    Pending,
    /// The session is locked: only lock surfaces are shown, and they get all
    /// input. The compositor keeps the session locked even if the app exits
    /// or crashes now, until a new lock is unlocked.
    Locked,
    /// The compositor refused the lock (another client holds one) or ended
    /// it. The lock surfaces show nothing; close them.
    Finished,
    /// Unlocked by [`crate::Window::unlock_session`]. Close the lock surfaces.
    Unlocked,
}

/// Returned when opening a [`crate::WindowKind::SessionLock`] window on a
/// compositor without `ext-session-lock-v1`.
#[derive(Debug, Error)]
#[error("Compositor doesn't support ext-session-lock-v1")]
pub struct SessionLockNotSupportedError;

/// Returned when opening a [`crate::WindowKind::SessionLock`] window without a
/// [`crate::WindowOptions::display_id`]: each lock surface covers one display.
#[derive(Debug, Error)]
#[error("A session lock window needs a display")]
pub struct SessionLockDisplayRequiredError;
