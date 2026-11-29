//! The shell's own plumbing: single instance, logging and the main window's
//! lifecycle. Paths, services and preferences are the views crate's `app`.

pub mod desktop_entry;
pub(crate) mod headless;
pub mod icon;
pub mod info_plist;
pub(crate) mod logging;
pub mod menu;
pub(crate) mod menu_bar;
pub(crate) mod platform;
pub mod single_instance;
pub(crate) mod tls;
pub mod version;
pub(crate) mod window;
