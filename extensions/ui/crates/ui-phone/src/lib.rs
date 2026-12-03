//! The phone shell: the frame, route stack and drawer, the screens, and the
//! bindings from the shared client state (`systemprompt-mobile`) to them,
//! shared by the iOS and Android hosts.
//!
//! A host mounts [`entry::spec`] with a [`PhoneState`] it builds for its
//! viewport ([`PhoneState::new`] for a live phone, [`PhoneState::offline`]
//! for pictures and tests); its root view reports a resize itself
//! ([`PhoneState::set_viewport`]). What needs the device (secure storage,
//! the push token, a pairing scan, opening an address, haptics) goes through
//! the [`DevicePlatform`] it implements.
//!
//! Every screen is one view function that draws Compact and Regular from the
//! size class of the viewport (U10). The view never reads the wall clock:
//! [`PhoneState::now`] is advanced by the poll and fixed by a test (X16).

pub mod bind;
pub mod clock;
pub mod entry;
pub mod live;
pub mod model;
pub mod platform;
pub mod registry;
pub mod route;
pub mod route_text;
pub mod state;
pub mod view;

pub use entry::{TITLE, spec};
pub use live::Client;
pub use platform::{
    DevicePlatform, DictationReport, DictationStop, Effect, HapticKind, LARGEST_PICK,
    MemoryPlatform, PickRefusal, PushPermission,
};
pub use route::{Destination, RouteStack, Screen};
pub use route_text::parse_route;
pub use state::{Intent, PhoneState};
pub use systemprompt_ui_components as components;
