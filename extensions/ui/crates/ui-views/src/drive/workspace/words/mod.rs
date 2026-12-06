//! Every word the open document's workspace shows, one table per language,
//! so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum WorkspaceWords {
        Workspace,
        Bar,
        Outline,
        ShowOutline,
        HideOutline,
        ResizeOutline,
        ShowMarks,
        Present,
        ExitPresent,
        Share,
        ShareLevel,
        Download,
        Mode,
        ModeRead,
        ModeEdit,
        EditLater,
        EditLevel,
        CmdEdit,
        CmdRead,
        HereNow,
        MoreHere,
        Loading,
        NextOpen,
        ImageLoading,
        PdfPrevious,
        PdfNext,
        PdfPage,
        PdfPageLoading,
        Unknown,
        Unviewable,
        Empty,
        MarksHere,
        Details,
        History,
        NoHistory,
        Comments,
        CommentsLoading,
        NextComments,
        Filter,
        FilterOpen,
        FilterResolved,
        NoOpen,
        NoResolved,
        NewComment,
        SendComment,
        OutlineCurrent,
        ReadOnly,
        PdfNoComments,
        AnchorOn,
        CommentGone,
        Reply,
        ReplyField,
        SendReply,
        CancelReply,
        Resolve,
        Reopen,
        Resolved,
        NextThread,
        CmdBack,
        CmdOutline,
        CmdMarks,
        CmdDrawer,
        CmdHeading,
        CmdPresent,
        CmdExitPresent,
        CmdShare,
        CmdDownload,
        CmdExportPdf,
        CmdExportMarkdown,
        CmdAskAgent,
        CmdNameMenu,
        CmdOpenInfo,
        CmdOpenComments,
        CmdOpenVersions,
        CmdOpenProposals,
        CmdOpenChats,
        CmdPrevious,
        CmdNext,
        CmdNewComment,
        CmdSendComment,
        CmdOpenThread,
        CmdReplyTo,
        CmdSendReply,
        CmdCancelReply,
        CmdResolve,
        CmdRestore,
        CmdReopen,
        CmdShowOpen,
        CmdShowResolved,
        CmdOpenOutline,
        CmdCloseOutline,
        CmdSelectThread,
        CmdClosePopup,
        PaneMore,
        PaneInfo,
        OpenInDrive,
        CmdOpenInDrive,
        CmdMore,
        CmdCloseMore,
        Saved,
        Saving,
        Unsaved,
        Offline,
        AccessChanged,
        Proposals,
        NoProposals,
        Panels,
        Sharing,
        NoSharing,
        Rename,
        Move,
        Restore,
        RestoreRevision,
        CmdRename,
        CmdMove,
    }
}

impl Catalogue for WorkspaceWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(super) fn count(word: WorkspaceWords, locale: Locale, count: usize) -> String {
    word.say(locale, &[("count", &count.to_string())])
}

pub(super) fn one(
    word: WorkspaceWords,
    locale: Locale,
    (name, value): (&'static str, &str),
) -> String {
    word.say(locale, &[(name, value)])
}

#[cfg(test)]
mod tests {
    use super::WorkspaceWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<WorkspaceWords>();
    }
}
