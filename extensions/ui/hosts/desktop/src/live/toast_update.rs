//! The action an update toast carries, and the frame intent and words it
//! maps to.

use systemprompt_ui_views::frame::FrameIntent;

use super::words::HostWords;

/// What an update toast's action does: restart into the ready update,
/// download the one found, or check again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAction {
    Restart,
    Download,
    Retry,
}

impl UpdateAction {
    pub(super) const fn intent(self) -> FrameIntent {
        match self {
            Self::Restart => FrameIntent::UpdateRestart,
            Self::Download => FrameIntent::UpdateDownload,
            Self::Retry => FrameIntent::CheckForUpdates,
        }
    }

    pub(super) const fn word(self) -> HostWords {
        match self {
            Self::Restart => HostWords::Restart,
            Self::Download => HostWords::Download,
            Self::Retry => HostWords::TryAgain,
        }
    }
}
