//! Views for the native UI: the hello view the desktop host shows, and the
//! window frame drawn from core's screen models.

pub mod approvals;
pub mod artifact;
pub mod brain;
pub mod composer;
pub mod docks;
pub mod drive;
pub mod frame;
pub mod governance;
pub mod hello;
pub mod home;
mod look;
pub mod notifications;
#[cfg(feature = "phone")]
pub mod phone;
pub mod pickers;
pub mod runs;
pub mod settings;
pub mod signin;
pub mod transcript;

pub use systemprompt_ui_components as components;
