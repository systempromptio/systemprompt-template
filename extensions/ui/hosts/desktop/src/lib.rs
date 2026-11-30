//! The desktop host: the live app against a signed-in instance (its state,
//! its bridge to the tokio side and its window), the platform layer the
//! window needs from the operating system, and the tour: the frame and
//! conversation states drawn from fixtures, every registered screen state
//! and the runner that checks them. A library, so the motion audit drives
//! the same host the tour checks.

pub mod frame_app;
pub mod live;
pub mod platform;
pub mod tour;
