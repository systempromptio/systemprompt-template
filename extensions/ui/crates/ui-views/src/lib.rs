//! Views for the native UI: the hello view the desktop host shows, and the
//! window frame drawn from core's screen models.

pub mod accounts;
pub mod approvals;
pub mod artifact;
pub mod brain;
pub mod business;
mod compact;
pub mod composer;
pub mod conversation;
pub mod docks;
pub mod drive;
pub mod editor;
pub mod frame;
pub mod governance;
pub mod hello;
pub mod home;
pub mod inline_artifact;
mod look;
pub mod notifications;
pub mod pickers;
pub mod plans;
pub mod remote;
pub mod scheduled;
pub mod settings;
pub mod sheet;
pub mod signin;
pub mod slides;
pub mod transcript;
pub mod update;

pub use systemprompt_ui_components as components;
