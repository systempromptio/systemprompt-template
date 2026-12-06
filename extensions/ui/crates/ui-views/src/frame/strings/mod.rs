//! Every word the frame shows, one table per language, so the view bodies
//! hold none.

pub(crate) mod foot;
mod sync;

use systemprompt_ui_components::locale::Plural;
use systemprompt_ui_screens::sidebar::{DayBucket, EmptyList};

pub(crate) use sync::{fix, instance, sync};

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum FrameWords {
        TitleBar,
        WindowControls,
        NoProject,
        SwitchProject,
        OpenProject,
        SignedOut,
        Sidebar,
        SessionList,
        NewSession,
        Untitled,
        LoadMore,
        LoadingMore,
        WaitingOne,
        WaitingOther,
        Running,
        ShowSubtasks,
        HideSubtasks,
        LoadingSessions,
        NoSessions,
        NoMatches,
        ClearSearch,
        RetrySessions,
        SessionsFailed,
        SessionsFailedCause,
        OpenPalette,
        SessionHeader,
        LoadingSession,
        Missing,
        Retrying,
        Attempt,
        Failed,
        OpenChanges,
        GroupGeneral,
        GroupSessions,
        GroupView,
        GroupGo,
        CmdPalette,
        CmdToggleSidebar,
        CmdOpenSession,
        CmdToggleSubtasks,
        CmdInstance,
        CmdStatus,
        StatusOpen,
        CmdFixSync,
        CmdOpenDestination,
        Details,
        Destinations,
        MoreDestinations,
        NotConnected,
        NoHarness,
        NoExtension,
        NotGranted,
        TurnedOff,
        Account,
        CloseSidebar,
        Search,
        Reading,
        Composer,
        Home,
        OpenSessions,
        CloseSession,
        CmdHome,
        CmdCloseTab,
        CmdNextTab,
        CmdPreviousTab,
        AccountMenu,
        MenuSettings,
        MenuSwitchInstance,
        MenuSignOut,
        FactProject,
        FactModel,
        FactMode,
        FactTokens,
        FactCost,
        FactGovernance,
        FactTodos,
        NoTodos,
        TodoProgress,
        SessionMenu,
        MenuCompact,
        MenuDelete,
        MenuClose,
        MenuCloseOthers,
        Cancel,
        DeleteSession,
        DeleteSessionBody,
        DayToday,
        DayYesterday,
        DayWeek,
        DayMonth,
        DayOlder,
        Changes,
        Count,
        FileOne,
        FileOther,
        CmdGoInbox,
        CmdGoDrive,
        CmdGoBrain,
        CmdGoGovernance,
        CmdGoSettings,
        FactRecord,
        TodoPending,
        TodoInProgress,
        TodoDone,
        TodoCancelled,
        FactLine,
        ListPair,
    }
}

impl Catalogue for FrameWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(crate) const PRODUCT: &str = "systemprompt";

#[must_use]
pub(crate) const fn english(key: FrameWords) -> &'static str {
    en::text(key)
}

#[must_use]
pub(crate) fn waiting_approvals(locale: Locale, n: u32) -> String {
    Plural::new(FrameWords::WaitingOne, FrameWords::WaitingOther).say(locale, u64::from(n), &[])
}

// Why: the mode's own name, capitalised, as the chip on a session row.
#[must_use]
pub(crate) fn mode(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[must_use]
pub(crate) fn sessions_failed(locale: Locale, cause: &str) -> String {
    FrameWords::SessionsFailedCause.say(locale, &[("cause", cause)])
}

#[must_use]
pub(crate) fn day(locale: Locale, bucket: DayBucket) -> &'static str {
    match bucket {
        DayBucket::Today => FrameWords::DayToday,
        DayBucket::Yesterday => FrameWords::DayYesterday,
        DayBucket::PreviousWeek => FrameWords::DayWeek,
        DayBucket::PreviousMonth => FrameWords::DayMonth,
        DayBucket::Older => FrameWords::DayOlder,
    }
    .text(locale)
}

#[must_use]
pub(crate) fn empty(locale: Locale, list: EmptyList) -> &'static str {
    match list {
        EmptyList::Loading => FrameWords::LoadingSessions,
        EmptyList::NoSessions => FrameWords::NoSessions,
        EmptyList::NoMatches => FrameWords::NoMatches,
    }
    .text(locale)
}

#[must_use]
pub(crate) fn delete_session(locale: Locale, title: &str) -> String {
    FrameWords::DeleteSession.say(locale, &[("title", title)])
}

#[must_use]
pub(crate) fn todo_progress(locale: Locale, done: usize, total: usize) -> String {
    FrameWords::TodoProgress.say(
        locale,
        &[("done", &done.to_string()), ("total", &total.to_string())],
    )
}

#[must_use]
pub(crate) fn attempt(locale: Locale, attempt: u32) -> String {
    FrameWords::Attempt.say(locale, &[("attempt", &attempt.to_string())])
}

#[must_use]
pub(crate) fn added(n: u64) -> String {
    format!("+{n}")
}

#[must_use]
pub(crate) fn removed(n: u64) -> String {
    format!("-{n}")
}

#[must_use]
pub(crate) fn changes(
    locale: Locale,
    files_changed: u64,
    added_lines: u64,
    removed_lines: u64,
) -> String {
    FrameWords::Changes.say(
        locale,
        &[
            ("files", &files(locale, files_changed)),
            ("added", &added(added_lines)),
            ("removed", &removed(removed_lines)),
        ],
    )
}

#[must_use]
pub(crate) fn count(locale: Locale, label: &str, n: u64) -> String {
    FrameWords::Count.say(locale, &[("label", label), ("count", &n.to_string())])
}

// Why: a token figure grouped in thousands, so a long run reads at a glance.
#[must_use]
pub(crate) fn tokens(n: u64) -> String {
    let digits = n.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(c);
    }
    grouped
}

// Why: the store prices in millionths of a dollar; four places keep a
// cheap run from reading as nothing.
#[must_use]
pub(crate) fn cost(microdollars: i64) -> String {
    let sign = if microdollars < 0 { "-" } else { "" };
    let n = microdollars.unsigned_abs();
    format!("{sign}${}.{:04}", n / 1_000_000, (n % 1_000_000) / 100)
}

#[must_use]
pub(crate) fn pair(locale: Locale, first: &str, second: &str) -> String {
    FrameWords::ListPair.say(locale, &[("first", first), ("second", second)])
}

#[must_use]
pub(crate) fn fact_line(locale: Locale, name: &str, value: &str) -> String {
    FrameWords::FactLine.say(locale, &[("name", name), ("value", value)])
}

#[must_use]
pub(crate) fn files(locale: Locale, n: u64) -> String {
    Plural::new(FrameWords::FileOne, FrameWords::FileOther).say(locale, n, &[])
}

#[cfg(test)]
mod tests {
    use super::FrameWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<FrameWords>();
    }
}
