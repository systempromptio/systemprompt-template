//! The window frame drawn from core's screen models: the title bar, the
//! sidebar of sessions, the session header and the frame that lays them out.
//!
//! Each part is a pure function from tokens, a core model and a size class to
//! an element. A press or a key never changes state here: it hands the host a
//! [`FrameIntent`] through the [`Dispatch`] function the host passes in, and
//! the host maps it to a harness action. [`commands`] is the one table of
//! every intent with its keybinding or palette entry.

mod commands;
mod drawer;
mod header;
mod home;
mod inspector;
mod motion;
mod sidebar;
mod status;
mod strings;
mod titlebar;
mod window;

pub use commands::{FrameCommand, destination_entries, frame_commands, frame_key, palette_entries};
pub use drawer::{DrawerAccess, DrawerDrag};
pub use header::session_header;
pub use home::home;
pub use motion::{SHARED_MATCH_PREFIX, shared_title};
pub use sidebar::{Destination, SidebarParts, sidebar};
pub use systemprompt_ui_components::size_class::SizeClass;
pub use titlebar::{TitleBarStatus, titlebar};
pub use window::{FrameEvents, FrameParts, frame};

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Fix;

/// What a press or a key in the frame asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameIntent {
    ToggleSidebar,
    OpenProjectSwitcher,
    OpenInstance,
    FixSync(Fix),
    NewSession,
    ClearSearch,
    SelectSession(SessionId),
    ToggleExpanded(SessionId),
    OpenPalette,
    ToggleInspector,
    OpenDestination(String),
}

impl FrameIntent {
    // Why: the intent's id in the command table is the variant's name.
    #[must_use]
    pub const fn command_id(&self) -> &'static str {
        match self {
            Self::ToggleSidebar => "ToggleSidebar",
            Self::OpenProjectSwitcher => "OpenProjectSwitcher",
            Self::OpenInstance => "OpenInstance",
            Self::FixSync(_) => "FixSync",
            Self::NewSession => "NewSession",
            Self::ClearSearch => "ClearSearch",
            Self::SelectSession(_) => "SelectSession",
            Self::ToggleExpanded(_) => "ToggleExpanded",
            Self::OpenPalette => "OpenPalette",
            Self::ToggleInspector => "ToggleInspector",
            Self::OpenDestination(_) => "OpenDestination",
        }
    }
}

/// How a view hands an intent to the host's state. A plain function so a
/// press handler can hold it without borrowing the view's inputs.
pub type Dispatch<S> = fn(&mut S, FrameIntent);
