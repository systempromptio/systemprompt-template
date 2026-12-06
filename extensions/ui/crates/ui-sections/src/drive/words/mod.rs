//! Every sentence the Drive section itself says, one table per language:
//! the failures it names, the notices it raises over a change that did not
//! go through, and what a host cannot serve yet.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Drive section says.
    pub enum DriveSay {
        NotChanged,
        NotUploaded,
        NotOpened,
        NotShared,
        NotCommented,
        NotRestored,
        NotDownloaded,
        Unreachable,
        NameEmpty,
        NameSeparator,
        IntoItself,
        NotText,
        FileUnread,
        NotSaved,
        MissingFile,
        CopyOf,
        WithheldHere,
        CanUpload,
        CanPageView,
        CanNewDocument,
        CanClipboard,
        CanSharing,
        CanRevisions,
        CanComments,
        CanDownload,
        FactAccess,
        FactFolder,
        FactUpdated,
        FactComments,
        CommentsCount,
        LevelView,
        LevelComment,
        LevelEdit,
        LevelShare,
        LevelOwn,
    }
}

impl Catalogue for DriveSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
