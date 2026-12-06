//! Why a Drive request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::DriveSay;
use crate::scheduled::{InstanceFault, ScheduledProblem};

/// Something a host may not be able to serve yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DriveCapability {
    Upload,
    PageView,
    NewDocument,
    Clipboard,
    Sharing,
    Revisions,
    Comments,
    Download,
}

impl DriveCapability {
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
    Withheld { capability: DriveCapability },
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
    #[error("the file could not be written where the person chose")]
    NotSaved,
    #[error("the document's file is missing from the instance's storage")]
    MissingFile,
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
            Self::NotSaved => DriveSay::NotSaved,
            Self::MissingFile => DriveSay::MissingFile,
        };
        say.text(locale).to_owned()
    }
}

/// What a notice is about: the change that did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DriveNoticeTitle {
    Changed,
    Uploaded,
    Opened,
    Shared,
    Commented,
    Restored,
    Downloaded,
}

impl DriveNoticeTitle {
    #[must_use]
    pub const fn words(self) -> DriveSay {
        match self {
            Self::Changed => DriveSay::NotChanged,
            Self::Uploaded => DriveSay::NotUploaded,
            Self::Opened => DriveSay::NotOpened,
            Self::Shared => DriveSay::NotShared,
            Self::Commented => DriveSay::NotCommented,
            Self::Restored => DriveSay::NotRestored,
            Self::Downloaded => DriveSay::NotDownloaded,
        }
    }
}

/// A change that did not go through, for the page to state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveNotice {
    pub title: DriveNoticeTitle,
    pub problem: DriveProblem,
}
