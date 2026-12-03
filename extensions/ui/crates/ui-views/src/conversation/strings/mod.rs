//! Every word the Conversation views show, one table per language, so the
//! view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence a Conversation view draws.
    pub enum ConversationWords {
        Today,
        Yesterday,
        Earlier,
        NoSessions,
        NoMatches,
        NoArchived,
        ListFailed,
        ShowMore,
        ShowArchived,
        BackToChats,
        Running,
        WaitingForYou,
        Failed,
        Updated,
        RunKind,
        ChatKind,
        You,
        YouAt,
        Writing,
        RunningTool,
        UsedTool,
        UsedTools,
        ToolDone,
        ToolRunning,
        Plan,
        PlanProgress,
        StepDone,
        StepActive,
        StepPending,
        OpenArtifact,
        HeldLabel,
        Allow,
        Deny,
        SendFailed,
        DraftKept,
        TryAgain,
        Ended,
        EndedNext,
        NewChat,
        OpenFailed,
        Conversation,
        JumpToLatest,
        NewMessages,
        Message,
        Ask,
        Mention,
        Attach,
        RemoveAttachment,
        Uploading,
        AttachmentRefused,
        TryAsking,
        SessionMenu,
        Rename,
        Archive,
        Restore,
        Delete,
        RenameTitle,
        TitleField,
        Save,
        Cancel,
        DeleteTitle,
        DeleteBody,
        ChooseAgent,
        MentionTitle,
        SearchMentions,
        NoMentions,
        MessageMenu,
        Copy,
        SelectText,
        Retry,
        EditResend,
        Revert,
        Copied,
        Done,
    }
}

impl Catalogue for ConversationWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
