//! The desktop host: the headless entry (the version line, the bundle's
//! plist, `login` and `run` with no window, the link parser), the live app
//! against a signed-in instance (its state, its bridge to the tokio side and
//! its window) and the platform layer the window needs from the operating
//! system. A library, so the tour crate (hosts/desktop-tour) drives the same
//! live app the window runs.

pub mod clock;
pub mod headless;
pub mod live;
/// Threads the host starts and joins at shutdown.
pub mod owned_thread;
pub mod platform;
