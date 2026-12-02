//! Every word the phone Library shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the phone Library draws.
    pub(crate) enum LibraryWords {
        Title,
        ScopeLabel,
        Recent,
        Mine,
        Shared,
        Chats,
        Search,
        Upload,
        Uploading,
        Refresh,
        Loading,
        Empty,
        NoMatches,
        ListFailed,
        Retry,
        More,
        FolderKind,
        Updated,
        FolderUp,
        PaneLabel,
        PaneRead,
        PaneComments,
        PaneShare,
        Opening,
        Unreadable,
        BodyFailed,
        Previous,
        Next,
        PageOf,
        PageLoading,
        CommentsLoading,
        NoComments,
        CommentsFailed,
        Resolved,
        Reply,
        ReplyTo,
        CancelReply,
        CommentField,
        Send,
        ReadOnly,
        PdfNoComments,
        Someone,
        Wrote,
        ShareHint,
        ShareLoading,
        ShareFailed,
        Owner,
        YourAccess,
        Inherited,
        LevelOwn,
        LevelEdit,
        LevelComment,
        LevelView,
        LevelShare,
        CopyLink,
        LinkCopied,
        LinkCopiedHint,
        PictureOf,
        NotOffered,
    }
}

impl Catalogue for LibraryWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LibraryWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<LibraryWords>();
    }
}
