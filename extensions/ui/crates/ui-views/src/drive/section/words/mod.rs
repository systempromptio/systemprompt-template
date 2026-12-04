//! Every word the Drive section's pages and sheets draw, one table per
//! language.
//!
//! What the section itself says (a refusal's reason, a notice's title) is its
//! own catalogue in `systemprompt_ui_sections::drive`.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_sections::drive::model::DocKind;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or a sentence of the Drive section's pages.
    pub enum DriveWords {
        Title,
        Scopes,
        Recent,
        Mine,
        Shared,
        Search,
        ClearSearch,
        Top,
        BackTo,
        Path,
        SortName,
        SortModified,
        SortKind,
        SortBy,
        SortTitle,
        New,
        NewTitle,
        NewFolder,
        NewDocument,
        NewSheet,
        NewDeck,
        Upload,
        Uploading,
        UploadFailed,
        Loading,
        EmptyFolder,
        EmptyRecent,
        EmptyShared,
        NoMatches,
        ListFailed,
        Offline,
        Retry,
        More,
        Folder,
        KindMarkdown,
        KindText,
        KindWord,
        KindSlides,
        KindSheet,
        KindPdf,
        KindImage,
        KindOther,
        OwnedBy,
        Actions,
        Open,
        Rename,
        Move,
        Copy,
        Share,
        Select,
        Trash,
        SelectedCount,
        SelectAll,
        Done,
        Picked,
        NameLabel,
        RenameTitle,
        Save,
        Create,
        Cancel,
        MoveTitle,
        CopyTitle,
        MoveHere,
        CopyHere,
        NoFolders,
        TrashTitle,
        TrashOne,
        TrashFolder,
        TrashMany,
        Trashed,
        Undo,
        Dismiss,
        Comments,
        CommentsCount,
        NoComments,
        AddComment,
        Post,
        Resolve,
        Reopen,
        Resolved,
        Revisions,
        NoRevisions,
        ByAgent,
        Restore,
        RestoreTitle,
        RestoreBody,
        Earlier,
        Latest,
        Proposed,
        DocLoading,
        NoPreview,
        EmptyDoc,
        DocFailed,
        PageOf,
        ShareTitle,
        FindPeople,
        Find,
        Level,
        CanView,
        CanComment,
        CanEdit,
        CanShare,
        Owner,
        Add,
        Invite,
        NobodyFound,
        People,
        OnlyOwner,
        Inherited,
        Remove,
        Invites,
        InviteWaiting,
        InviteClaimed,
        Links,
        NoLinks,
        CreateLink,
        LinkMade,
        CopyLink,
        LinkOpened,
        LinkExpires,
        Revoke,
        ShareLoading,
    }
}

impl Catalogue for DriveWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

impl DriveWords {
    #[must_use]
    pub const fn new_document(kind: DocKind) -> Self {
        match kind {
            DocKind::Sheet => Self::NewSheet,
            DocKind::Slides => Self::NewDeck,
            DocKind::Markdown
            | DocKind::Text
            | DocKind::Word
            | DocKind::Pdf
            | DocKind::Image
            | DocKind::Other => Self::NewDocument,
        }
    }
}
