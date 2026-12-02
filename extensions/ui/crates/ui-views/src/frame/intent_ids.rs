//! Each frame intent's id in the command table, and the intent an id stands
//! for when its command needs no target.

use systemprompt_screens::governance::Fix;

use super::FrameIntent;
use super::work::WorkIntent;

impl FrameIntent {
    // Why: the intent's id in the command table is the variant's name; the
    // two side toggles keep the ids Settings > Shortcuts and the palette
    // have always listed them under.
    #[must_use]
    pub const fn command_id(&self) -> &'static str {
        match self {
            Self::Work(WorkIntent::ToggleSidebar) => "ToggleSidebar",
            Self::Work(WorkIntent::TogglePane) => "ToggleInspector",
            Self::Work(_) => "Work",
            Self::OpenProjectSwitcher => "OpenProjectSwitcher",
            Self::OpenInstance => "OpenInstance",
            Self::FixSync(_) => "FixSync",
            Self::NewSession => "NewSession",
            Self::ClearSearch => "ClearSearch",
            Self::SelectSession(_) => "SelectSession",
            Self::ToggleExpanded(_) => "ToggleExpanded",
            Self::OpenPalette => "OpenPalette",
            Self::OpenDestination(_) => "OpenDestination",
            Self::ShowStatus => "ShowStatus",
            Self::RetrySessions => "RetrySessions",
            Self::OpenHome => "OpenHome",
            Self::CloseSession(_) => "CloseSession",
            Self::NextOpenSession => "NextOpenSession",
            Self::PrevOpenSession => "PrevOpenSession",
            Self::SignOut => "SignOut",
            Self::CloseOtherSessions(_) => "CloseOtherSessions",
            Self::SessionAction(..) => "SessionAction",
            Self::ConfirmDelete => "ConfirmDelete",
            Self::CancelDelete => "CancelDelete",
            Self::OpenChange(_) => "OpenChange",
            Self::CloseChange => "CloseChange",
            Self::ExpandFold(_) => "ExpandFold",
            Self::ConfirmRevert => "ConfirmRevert",
            Self::CancelRevert => "CancelRevert",
            Self::Unrevert => "Unrevert",
            Self::ConfirmRename => "ConfirmRename",
            Self::CancelRename => "CancelRename",
            Self::GoBack => "GoBack",
            Self::GoForward => "GoForward",
            Self::PrevSession => "PrevSession",
            Self::NextSession => "NextSession",
            Self::PrevUnseen => "PrevUnseen",
            Self::NextUnseen => "NextUnseen",
            Self::SearchSessions => "SearchSessions",
            Self::ReopenClosedSession => "ReopenClosedSession",
            Self::ToggleFullscreen => "ToggleFullscreen",
            Self::About => "About",
            Self::ExportLogs => "ExportLogs",
            Self::Quit => "Quit",
            Self::ZoomIn => "ZoomIn",
            Self::ZoomOut => "ZoomOut",
            Self::ZoomReset => "ZoomReset",
            Self::CheckForUpdates => "CheckForUpdates",
            Self::UpdateDownload => "UpdateDownload",
            Self::UpdateCancel => "UpdateCancel",
            Self::UpdateRestart => "UpdateRestart",
            Self::UpdateLater => "UpdateLater",
            Self::ShowReleaseNotes => "ShowReleaseNotes",
            Self::SelectLayer(_) => "SelectLayer",
        }
    }

    #[must_use]
    pub fn from_command_id(id: &str) -> Option<Self> {
        UNTARGETED.iter().find(|i| i.command_id() == id).cloned()
    }
}

const UNTARGETED: &[FrameIntent] = &[
    FrameIntent::Work(WorkIntent::ToggleSidebar),
    FrameIntent::Work(WorkIntent::TogglePane),
    FrameIntent::OpenProjectSwitcher,
    FrameIntent::OpenInstance,
    FrameIntent::FixSync(Fix::SyncNow),
    FrameIntent::NewSession,
    FrameIntent::ClearSearch,
    FrameIntent::OpenPalette,
    FrameIntent::ShowStatus,
    FrameIntent::RetrySessions,
    FrameIntent::OpenHome,
    FrameIntent::NextOpenSession,
    FrameIntent::PrevOpenSession,
    FrameIntent::SignOut,
    FrameIntent::GoBack,
    FrameIntent::GoForward,
    FrameIntent::PrevSession,
    FrameIntent::NextSession,
    FrameIntent::PrevUnseen,
    FrameIntent::NextUnseen,
    FrameIntent::SearchSessions,
    FrameIntent::ReopenClosedSession,
    FrameIntent::ToggleFullscreen,
    FrameIntent::About,
    FrameIntent::ExportLogs,
    FrameIntent::Quit,
    FrameIntent::ZoomIn,
    FrameIntent::ZoomOut,
    FrameIntent::ZoomReset,
    FrameIntent::CheckForUpdates,
    FrameIntent::UpdateDownload,
    FrameIntent::UpdateRestart,
    FrameIntent::ShowReleaseNotes,
];
