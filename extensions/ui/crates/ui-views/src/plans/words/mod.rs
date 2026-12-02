//! Every word the plans panel and the plans dock show, one table per
//! language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the plans panel or the plans dock draws.
    pub(crate) enum PlanWords {
        Title,
        NoRunner,
        Unavailable,
        Empty,
        Back,
        Offline,
        Retry,
        AskAccess,
        Phases,
        Decide,
        ListOne,
        ListMany,
        ListBlocked,
        StateDraft,
        StateCancelled,
        StateFinished,
        StateBlocked,
        StateWaiting,
        StateRunning,
        StatePaused,
        StateActive,
        StatusPending,
        StatusRunning,
        StatusVerifying,
        StatusWaiting,
        StatusPerson,
        StatusInterrupted,
        StatusDone,
        StatusBlocked,
        StatusCancelled,
        StatusSkipped,
        WillPerson,
        WillAgent,
        WillHere,
        WillAnyone,
        CheckCommand,
        CheckAi,
        CheckPerson,
        CheckNone,
        RoundOf,
        Minutes,
        Files,
        Interrupted,
        Why,
        LevelSimple,
        LevelMedium,
        LevelHigh,
        ByAi,
        ByPerson,
        Activate,
        Revise,
        RunAll,
        RunNext,
        Pause,
        CancelPlan,
        RunStep,
        RetryStep,
        Approve,
        MarkDone,
        CancelStep,
        ActionFailed,
        BannerDraft,
        BannerPaused,
        BannerFinished,
        BannerBlocked,
        BannerQuestions,
        TabPhases,
        TabDecisions,
        TabActivity,
        Tabs,
        DecisionPending,
        DecisionAnswered,
        DecisionDecided,
        DecisionValidated,
        DecisionSuperseded,
        DecisionsPending,
        DecisionsRest,
        DecisionsEmpty,
        DecisionAnswer,
        DecisionBlocks,
        Answer,
        ActivityEmpty,
        ActivityStep,
        ActivityAsked,
        ActivityDecided,
        ActivityAnswered,
        ActivityLine,
        DockPlan,
        DockTo,
        DockBlocks,
        DockPosition,
        DockFooter,
        DockLater,
        DockSend,
        DockOwn,
        DockOptions,
        DockFailed,
        CmdOpen,
        CmdBack,
        CmdPhases,
        CmdDecisions,
        CmdActivity,
        CmdActivate,
        CmdRevise,
        CmdRunAll,
        CmdRunNext,
        CmdPause,
        CmdCancelPlan,
        CmdRunStep,
        CmdRetryStep,
        CmdApproveStep,
        CmdMarkDone,
        CmdCancelStep,
        CmdAnswer,
        CmdRefresh,
        CmdAskAccess,
        CmdPickFirst,
        CmdSend,
        CmdLater,
    }
}

impl Catalogue for PlanWords {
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
    use super::PlanWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PlanWords>();
    }
}
