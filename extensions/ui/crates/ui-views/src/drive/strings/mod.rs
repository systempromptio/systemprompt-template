//! Every word the Drive page shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;
mod say;

pub(crate) use say::{
    FOLDED, accept_from, ago, comment_label, conflicts, denied, describe, failures, folded,
    issues_summary, items, moved, not_admitted, problems, reject_from, review_from, revision,
    saved, sort_label, sync, syncing, syncs_to,
};

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum DriveWords {
        Drive,
        Path,
        Tree,
        Loading,
        Search,
        SearchHint,
        SortBy,
        SortUpdated,
        SortName,
        SortSize,
        Expand,
        Collapse,
        LoadMore,
        LoadingMore,
        Empty,
        OfflineEmpty,
        NoMatches,
        OpenInBrowser,
        SignInAsYourself,
        ReviewWhere,
        ReviewFrom,
        Accept,
        Reject,
        AcceptFrom,
        RejectFrom,
        ProposalLanded,
        ProposalDeclined,
        Unavailable,
        Retry,
        NextLoad,
        OfflineTitle,
        Offline,
        Saved,
        DeniedTitle,
        DeniedPolicy,
        DeniedRule,
        NextDenied,
        AskAccess,
        HarnessWithheld,
        ExtensionNotAdmitted,
        Preview,
        ClosePreview,
        PreviewLoading,
        NoBody,
        Truncated,
        Details,
        Revisions,
        NoRevisions,
        Revision,
        NextPreview,
        Sync,
        Conflict,
        NotSynced,
        Synced,
        SyncPaused,
        Syncing,
        SyncingFigures,
        OfTotal,
        ItemOne,
        ItemOther,
        RetrySync,
        Resolve,
        ShowIssues,
        HideIssues,
        IssuesSummary,
        ProblemOne,
        ProblemOther,
        ConflictOne,
        ConflictOther,
        FailureOne,
        FailureOther,
        NextConflict,
        NextSync,
        SyncFolder,
        SyncsTo,
        NoFolder,
        ChooseFolder,
        ChangeFolder,
        StopSync,
        NextFolder,
        Comments,
        CommentLabel,
        NoComments,
        CommentsLoading,
        Resolved,
        Reply,
        ReplyField,
        SendReply,
        CancelReply,
        ResolveThread,
        NextThread,
        Folded,
        KindFolder,
        KindMarkdown,
        KindText,
        KindCode,
        KindImage,
        KindOther,
        Modified,
        SyncIn,
        SyncPending,
        SyncTwoPlaces,
        SyncCloudOnly,
        AgoNow,
        AgoMinutes,
        AgoHours,
        AgoDays,
        Bytes,
        Kilobytes,
        Megabytes,
        Gigabytes,
        Terabytes,
        DecimalMark,
        CmdOpenCrumb,
        CmdSort,
        CmdClearSearch,
        CmdReload,
        CmdSyncNow,
        CmdShowIssues,
        CmdResolve,
        CmdReview,
        CmdAccept,
        CmdReject,
        CmdAsk,
        CmdChooseFolder,
        CmdStopSync,
        CmdReplyTo,
        CmdSendReply,
        CmdDiscardReply,
        CmdResolveThread,
        CmdOpenReference,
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

// Why: the host's toasts read these before they take a language.
pub const PROPOSAL_LANDED: &str = en::text(DriveWords::ProposalLanded);
pub const PROPOSAL_DECLINED: &str = en::text(DriveWords::ProposalDeclined);

#[cfg(test)]
mod tests {
    use super::DriveWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<DriveWords>();
    }
}
