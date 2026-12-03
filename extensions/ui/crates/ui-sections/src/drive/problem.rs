//! Why a Drive request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::DriveSay;
use crate::scheduled::{InstanceFault, ScheduledProblem};

/// Something a host may not be able to serve yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    Upload,
    PageView,
    NewDocument,
    Clipboard,
    Sharing,
    Revisions,
    Comments,
    Download,
}

impl Capability {
    #[must_use]
    pub const fn words(self) -> DriveSay {
        match self {
            Self::Upload => DriveSay::CanUpload,
            Self::PageView => DriveSay::CanPageView,
            Self::NewDocument => DriveSay::CanNewDocument,
            Self::Clipboard => DriveSay::CanClipboard,
            Self::Sharing => DriveSay::CanSharing,
            Self::Revisions => DriveSay::CanRevisions,
            Self::Comments => DriveSay::CanComments,
            Self::Download => DriveSay::CanDownload,
        }
    }
}

/// Why a Drive request did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DriveProblem {
    #[error("this host does not serve {capability:?} yet")]
    Withheld { capability: Capability },
    #[error("no instance is signed in to reach the Drive")]
    Unreachable,
    #[error("the name is empty")]
    NameEmpty,
    #[error("the name holds a path separator")]
    NameSeparator,
    #[error("a folder cannot be moved into itself")]
    IntoItself,
    #[error("the content is not text this app reads")]
    NotText,
    #[error("the file picked could not be read")]
    FileUnread,
    #[error("the instance did not carry the request out: {0:?}")]
    Instance(InstanceFault),
}

impl DriveProblem {
    #[must_use]
    pub const fn is_offline(self) -> bool {
        matches!(self, Self::Instance(InstanceFault::Network))
    }

    // Why: the reason as the page states it; a withheld capability is named,
    // and an instance's refusal reads as it does in every section.
    #[must_use]
    pub fn text(self, locale: Locale) -> String {
        let say = match self {
            Self::Withheld { capability } => {
                return DriveSay::WithheldHere
                    .say(locale, &[("what", capability.words().text(locale))]);
            },
            Self::Instance(fault) => return ScheduledProblem::Instance(fault).text(locale),
            Self::Unreachable => DriveSay::Unreachable,
            Self::NameEmpty => DriveSay::NameEmpty,
            Self::NameSeparator => DriveSay::NameSeparator,
            Self::IntoItself => DriveSay::IntoItself,
            Self::NotText => DriveSay::NotText,
            Self::FileUnread => DriveSay::FileUnread,
        };
        say.text(locale).to_owned()
    }
}

/// What a notice is about: the change that did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoticeTitle {
    NotChanged,
    NotUploaded,
    NotOpened,
    NotShared,
    NotCommented,
    NotRestored,
    NotDownloaded,
}

impl NoticeTitle {
    #[must_use]
    pub const fn words(self) -> DriveSay {
        match self {
            Self::NotChanged => DriveSay::NotChanged,
            Self::NotUploaded => DriveSay::NotUploaded,
            Self::NotOpened => DriveSay::NotOpened,
            Self::NotShared => DriveSay::NotShared,
            Self::NotCommented => DriveSay::NotCommented,
            Self::NotRestored => DriveSay::NotRestored,
            Self::NotDownloaded => DriveSay::NotDownloaded,
        }
    }
}

/// A change that did not go through, for the page to state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveNotice {
    pub title: NoticeTitle,
    pub problem: DriveProblem,
}
