//! The window frame drawn from core's screen models: the title bar, the
//! sidebar of sessions, the session header and the frame that lays them out.
//!
//! Each part is a pure function from tokens, a core model and a size class to
//! an element. A press never changes state here: it hands the host a
//! [`FrameIntent`] through the [`Dispatch`] function the host passes in, and
//! the host maps it to a harness action.

mod header;
mod motion;
mod sidebar;
mod size;
mod strings;
mod titlebar;
mod window;

pub use header::session_header;
pub use motion::{SHARED_MATCH_PREFIX, shared_title};
pub use sidebar::sidebar;
pub use size::SizeClass;
pub use titlebar::{TitleBarStatus, titlebar};
pub use window::{FrameParts, frame};

use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::Fix;

/// What a press in the frame asks the host to do.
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
}

/// How a view hands an intent to the host's state. A plain function so a
/// press handler can hold it without borrowing the view's inputs.
pub type Dispatch<S> = fn(&mut S, FrameIntent);
