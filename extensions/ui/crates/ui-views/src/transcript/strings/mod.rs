//! Every word the transcript shows, one table per language, so the view bodies
//! hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod counts;
mod en;
pub(crate) mod errors;
mod es;
mod fr;
mod nl;
mod say;

pub use counts::tokens;
pub use say::explain;
pub(crate) use say::{
    ago, day, decided, decided_elsewhere, decision, duration, earlier, lapses, reconnecting,
    reply_figures, thinking_for, toggle, unseen, will_happen,
};

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum TranscriptWords {
        Transcript,
        Loading,
        You,
        Assistant,
        Copy,
        Copied,
        RevertToHere,
        ShowMore,
        ShowLess,
        MessageActions,
        Reasoning,
        ReasoningLive,
        ReasoningFor,
        Working,
        ShowDetails,
        HideDetails,
        Input,
        Output,
        Changes,
        NewBelow,
        NewBelowMany,
        JumpToEnd,
        LoadEarlier,
        Retry,
        RetryLoad,
        Approval,
        AskedBy,
        Compacted,
        Unavailable,
        OfflineTitle,
        Offline,
        FactRule,
        FactGrant,
        GrantOnce,
        FactLapses,
        LapsesNow,
        LapsesMinutes,
        LapsesHours,
        TimedOut,
        WaitingDecision,
        GoToRequest,
        NotFound,
        RuleHeld,
        Running,
        Waiting,
        Done,
        FailedTool,
        RuleTitle,
        DeniedByYou,
        Stopped,
        NextRule,
        NextRejected,
        NextTool,
        NextLoad,
        NextApproval,
        NextStream,
        NextRefused,
        Paused,
        RefusedOpen,
        Reconnecting,
        ReconnectingAttempt,
        SentAt,
        AtUtc,
        ApprovedOnce,
        ApprovedSession,
        AlwaysAllowed,
        Denied,
        DeniedBecause,
        DecidedByYou,
        DecidedElsewhere,
        DecidedByOther,
        Today,
        Yesterday,
        DaysAgo,
        LastWeek,
        WeeksAgo,
        JustNow,
        MinAgo,
        HoursAgo,
        DaysShort,
        ExitCode,
        WillRead,
        WillReadMany,
        WillChange,
        WillChangeMany,
        WillRun,
        WillFetch,
        WillOutside,
        WillUse,
        TokenOne,
        TokenOther,
        UsageFirst,
        UsageIn,
        UsageInCached,
        UsageOut,
        PaletteFocusHeld,
        PaletteJump,
        PaletteEarlier,
        PaletteReload,
        PaletteCopy,
        PaletteRevert,
        PaletteOpenReference,
    }
}

impl Catalogue for TranscriptWords {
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
    use super::TranscriptWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<TranscriptWords>();
    }
}
