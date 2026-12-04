//! Every word the Scheduled views show, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Elapsed, Locale, ago};

use super::model::{RoutinePlace, RoutineRunState, ScheduledTab, Until};

mod compact;
mod en;
mod es;
mod fr;
mod nl;
mod schedule;

pub use compact::{CompactWords, word_at};
pub use schedule::{SchedulePreset, preset_of, schedule_words};

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the Scheduled list or detail draws.
    pub enum ScheduledWords {
        Title,
        TabsLabel,
        TabMine,
        TabShared,
        TabCloud,
        TabPaused,
        NewTask,
        Search,
        Filters,
        FilterStatus,
        FilterOwner,
        FilterActive,
        FilterPaused,
        FilterFailing,
        FilterRunning,
        StatusActive,
        StatusPaused,
        StatusInvalid,
        StatusFinished,
        StatusError,
        StatusRunning,
        StatusQueued,
        StatusFailing,
        StatusManual,
        ColName,
        ColStatus,
        ColNext,
        ColLast,
        ColOwner,
        SortedUp,
        SortedDown,
        SortBy,
        UntilNow,
        UntilMinutes,
        UntilHours,
        UntilDays,
        NotScheduled,
        NeverRan,
        FailedInARow,
        RowMenu,
        RunNow,
        Pause,
        Resume,
        Duplicate,
        MoveHere,
        Delete,
        Cancel,
        DeleteTitle,
        DeleteSelectedTitle,
        DeleteBody,
        Select,
        SelectAll,
        Selected,
        Bulk,
        ClearSelection,
        PauseSelected,
        ResumeSelected,
        DeleteSelected,
        Loading,
        Empty,
        NoMatch,
        Offline,
        FailedTitle,
        FailedNext,
        Retry,
        RefusedTitle,
        RefusedNext,
        Unread,
        PlaceLocal,
        PlaceCloud,
        RepeatNone,
        RepeatDaily,
        RepeatWeekdays,
        RepeatDays,
        RepeatMonthly,
        RepeatCron,
        RepeatNever,
        InZone,
        And,
        Day0,
        Day1,
        Day2,
        Day3,
        Day4,
        Day5,
        Day6,
        RunQueued,
        RunRunning,
        RunOk,
        RunLate,
        RunFailed,
        RunBlocked,
        RunMissed,
        RunSkipped,
        RunCancelled,
        RunLine,
        Duration,
        Back,
        DetailLabel,
        Schedule,
        NextRun,
        RunsOn,
        Prompt,
        Agent,
        Model,
        Credentials,
        NoCredentials,
        RecentRuns,
        NoRuns,
        RunsEmptyLine,
        AllRuns,
        Enabled,
        EnabledHint,
        Edit,
        History,
        NoHistory,
        HistoryEmptyLine,
        ChangeCreated,
        ChangeEdited,
        ChangeSchedule,
        ChangePrompt,
        ChangePaused,
        ChangeResumed,
        CmdOpen,
        CmdMenu,
        CmdCloseMenu,
        CmdRunNow,
        CmdPause,
        CmdResume,
        CmdDuplicate,
        CmdMoveHere,
        CmdDelete,
        CmdConfirmDelete,
        CmdCancelDelete,
        CmdSelect,
        CmdNew,
        CmdSearch,
        CmdClearSearch,
        CmdShowMine,
        CmdShowShared,
        CmdShowCloud,
        CmdShowPaused,
        CmdAllStates,
        CmdAllOwners,
        CmdSortName,
        CmdSortNext,
        CmdSortLast,
        CmdRetry,
        CmdBack,
        CmdEdit,
        CmdToggleEnabled,
        CmdOpenRun,
        CmdAllRuns,
    }
}

impl Catalogue for ScheduledWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[must_use]
pub fn word(locale: Locale, key: ScheduledWords) -> &'static str {
    key.text(locale)
}

#[must_use]
pub fn one(locale: Locale, key: ScheduledWords, (name, value): (&'static str, &str)) -> String {
    key.say(locale, &[(name, value)])
}

#[must_use]
pub fn count(locale: Locale, key: ScheduledWords, n: usize) -> String {
    key.say(locale, &[("count", &n.to_string())])
}

#[must_use]
pub const fn tab_key(tab: ScheduledTab) -> ScheduledWords {
    match tab {
        ScheduledTab::Mine => ScheduledWords::TabMine,
        ScheduledTab::Shared => ScheduledWords::TabShared,
        ScheduledTab::Cloud => ScheduledWords::TabCloud,
        ScheduledTab::Paused => ScheduledWords::TabPaused,
    }
}

#[must_use]
pub const fn run_key(state: RoutineRunState) -> ScheduledWords {
    match state {
        RoutineRunState::Queued => ScheduledWords::RunQueued,
        RoutineRunState::Running => ScheduledWords::RunRunning,
        RoutineRunState::Ok => ScheduledWords::RunOk,
        RoutineRunState::Late => ScheduledWords::RunLate,
        RoutineRunState::Failed => ScheduledWords::RunFailed,
        RoutineRunState::Blocked => ScheduledWords::RunBlocked,
        RoutineRunState::Missed => ScheduledWords::RunMissed,
        RoutineRunState::Skipped => ScheduledWords::RunSkipped,
        RoutineRunState::Cancelled => ScheduledWords::RunCancelled,
    }
}

#[must_use]
pub const fn place_key(place: RoutinePlace) -> ScheduledWords {
    match place {
        RoutinePlace::Local => ScheduledWords::PlaceLocal,
        RoutinePlace::Cloud => ScheduledWords::PlaceCloud,
    }
}

#[must_use]
pub fn until(locale: Locale, when: Until) -> String {
    let n = |key: ScheduledWords, v: u64| key.say(locale, &[("count", &v.to_string())]);
    match when {
        Until::Now | Until::Minutes(0) => word(locale, ScheduledWords::UntilNow).to_owned(),
        Until::Minutes(v) => n(ScheduledWords::UntilMinutes, v),
        Until::Hours(v) => n(ScheduledWords::UntilHours, v),
        Until::Days(v) => n(ScheduledWords::UntilDays, v),
    }
}

#[must_use]
pub fn since(locale: Locale, when: Elapsed) -> String {
    ago(locale, when)
}

// Why: a run reads as its state and when it was, "Failed · 2 hours ago".
#[must_use]
pub fn run_line(locale: Locale, state: RoutineRunState, when: Elapsed) -> String {
    ScheduledWords::RunLine.say(
        locale,
        &[
            ("state", word(locale, run_key(state))),
            ("when", &since(locale, when)),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::{CompactWords, ScheduledWords, Until, until, word_at};
    use systemprompt_ui_components::locale::Locale;
    use systemprompt_ui_components::locale::parity::assert_parity;
    use systemprompt_ui_components::size_class::SizeClass;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ScheduledWords>();
        assert_parity::<CompactWords>();
    }

    #[test]
    fn a_phone_says_schedule_where_a_desktop_says_task() {
        let at = |size| word_at(Locale::En, size, ScheduledWords::NewTask);
        assert_eq!(at(SizeClass::Compact), "New schedule");
        assert_eq!(at(SizeClass::Regular), "New task");
        let kept = word_at(Locale::En, SizeClass::Compact, ScheduledWords::Retry);
        assert_eq!(kept, "Try again");
    }

    #[test]
    fn a_next_run_reads_ahead_in_the_locale() {
        assert_eq!(until(Locale::En, Until::Hours(3)), "in 3 h");
        assert_eq!(until(Locale::Fr, Until::Minutes(5)), "dans 5 min");
        assert_eq!(until(Locale::Nl, Until::Now), "nu");
    }
}
