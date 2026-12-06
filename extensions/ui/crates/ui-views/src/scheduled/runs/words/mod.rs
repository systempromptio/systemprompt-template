//! Every word the run viewer and the runs panel show, one table per
//! language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum RunViewWords {
        Back,
        ReadOnly,
        Conversation,
        Result,
        Pending,
        NoResult,
        Log,
        LogHint,
        ShowLog,
        HideLog,
        Turns,
        Cost,
        Started,
        NotStarted,
        Took,
        DurationShort,
        DurationMinutes,
        DurationHours,
        Attempt,
        Question,
        Reply,
        ReplyHint,
        SendReply,
        Stop,
        Stopping,
        Rerun,
        Rerunning,
        Edit,
        OpenChat,
        Facts,
        Loading,
        ViewFailed,
        Gone,
        Offline,
        Retry,
        AskAccess,
        ActionFailed,
        Unread,
        StateQueued,
        StateRunning,
        StateWaiting,
        StateAsking,
        StateDone,
        StateLate,
        StateFailed,
        StateBlocked,
        StateMissed,
        StateSkipped,
        StateCancelled,
        TriggerSchedule,
        TriggerManual,
        TriggerCatchUp,
        TriggerOnce,
        TriggerEvent,
        TriggerRetry,
        Runs,
        RunsOf,
        Scope,
        ScopeRoutine,
        ScopeEvery,
        Filter,
        FilterAll,
        FilterLive,
        FilterNeedsYou,
        FilterFailed,
        FilterDone,
        Empty,
        EmptyFiltered,
        PanelFailed,
        LiveCount,
        More,
        CmdOpen,
        CmdRefresh,
        CmdMore,
        CmdScopeRoutine,
        CmdScopeEvery,
        CmdFilterAll,
        CmdFilterLive,
        CmdFilterNeedsYou,
        CmdFilterFailed,
        CmdFilterDone,
        CmdBack,
        CmdStop,
        CmdRerun,
        CmdAnswerFirst,
        CmdSendReply,
        CmdToggleLog,
        CmdOpenChat,
        CmdRetry,
        CmdAskAccess,
        CmdEditTask,
        NoticeFinished,
        NoticeFailed,
        NoticeOf,
        NoticeOpen,
    }
}

impl Catalogue for RunViewWords {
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
    use super::RunViewWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<RunViewWords>();
    }
}
