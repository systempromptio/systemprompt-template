//! The transcript's sentences that carry a figure, a name or a choice, each
//! said in the reader's language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::TranscriptWords as W;
use crate::transcript::ApprovalDecision;

// Why: a cause and the next step, joined the one way every message here is.
#[must_use]
pub fn explain(cause: impl AsRef<str>, next_step: &str) -> String {
    let cause = cause.as_ref().trim().trim_end_matches('.');
    if cause.is_empty() {
        return next_step.to_owned();
    }
    format!("{cause}. {next_step}")
}

fn count(locale: Locale, key: W, n: i64) -> String {
    key.say(locale, &[("count", &n.to_string())])
}

#[must_use]
pub(crate) fn reconnecting(locale: Locale, attempt: u32) -> String {
    if attempt <= 1 {
        W::Reconnecting.text(locale).to_owned()
    } else {
        W::ReconnectingAttempt.say(locale, &[("attempt", &attempt.to_string())])
    }
}

#[must_use]
pub(crate) fn lapses(locale: Locale, ms: i64) -> String {
    let minutes = (ms.max(0) + 59_999) / 60_000;
    match minutes {
        0 => W::LapsesNow.text(locale).to_owned(),
        1..=59 => W::LapsesMinutes.say(locale, &[("minutes", &minutes.to_string())]),
        _ => W::LapsesHours.say(
            locale,
            &[
                ("hours", &(minutes / 60).to_string()),
                ("minutes", &(minutes % 60).to_string()),
            ],
        ),
    }
}

#[must_use]
pub(crate) const fn decision(decision: ApprovalDecision) -> W {
    match decision {
        ApprovalDecision::Allowed => W::ApprovedOnce,
        ApprovalDecision::AllowedForSession => W::ApprovedSession,
        ApprovalDecision::AllowedAlways => W::AlwaysAllowed,
        ApprovalDecision::Denied => W::Denied,
    }
}

#[must_use]
pub(crate) fn decided(locale: Locale, d: ApprovalDecision) -> String {
    W::DecidedByYou.say(locale, &[("decision", decision(d).text(locale))])
}

#[must_use]
pub(crate) fn decided_elsewhere(locale: Locale, d: ApprovalDecision, by: Option<&str>) -> String {
    let said = decision(d).text(locale);
    by.map_or_else(
        || W::DecidedElsewhere.say(locale, &[("decision", said)]),
        |who| W::DecidedByOther.say(locale, &[("decision", said), ("who", who)]),
    )
}

#[must_use]
pub(crate) fn day(locale: Locale, days_ago: i64) -> String {
    match days_ago {
        i64::MIN..=0 => W::Today.text(locale).to_owned(),
        1 => W::Yesterday.text(locale).to_owned(),
        2..=6 => count(locale, W::DaysAgo, days_ago),
        7..=13 => W::LastWeek.text(locale).to_owned(),
        _ => count(locale, W::WeeksAgo, days_ago / 7),
    }
}

#[must_use]
pub(crate) fn ago(locale: Locale, ms: i64) -> String {
    let minutes = ms / 60_000;
    match minutes {
        i64::MIN..=0 => W::JustNow.text(locale).to_owned(),
        1..=59 => count(locale, W::MinAgo, minutes),
        60..=1439 => count(locale, W::HoursAgo, minutes / 60),
        _ => count(locale, W::DaysShort, minutes / 1440),
    }
}

// Why: units are symbols in every language; only the decimal mark moves.
#[must_use]
pub(crate) fn duration(locale: Locale, ms: i64) -> String {
    if ms < 1000 {
        return format!("{ms} ms");
    }
    let said = format!("{:.1} s", ms as f64 / 1000.0);
    if locale == Locale::En {
        said
    } else {
        said.replace('.', ",")
    }
}

// Why: what answering yes will do, in one sentence, from the permission
// core asks for; the exact subject follows it in mono.
#[must_use]
pub(crate) fn will_happen(locale: Locale, permission: &str, many: bool) -> String {
    let key = match (permission, many) {
        ("read", false) => W::WillRead,
        ("read", true) => W::WillReadMany,
        ("edit" | "write", false) => W::WillChange,
        ("edit" | "write", true) => W::WillChangeMany,
        ("bash" | "shell", _) => W::WillRun,
        ("webfetch", _) => W::WillFetch,
        ("external_directory", _) => W::WillOutside,
        _ => return W::WillUse.say(locale, &[("permission", permission)]),
    };
    key.text(locale).to_owned()
}

#[must_use]
pub(crate) fn toggle(locale: Locale, what: &str, open: bool) -> String {
    let key = if open { W::HideDetails } else { W::ShowDetails };
    key.say(locale, &[("what", what)])
}

#[must_use]
pub(crate) fn unseen(locale: Locale, n: usize) -> String {
    if n <= 1 {
        W::NewBelow.text(locale).to_owned()
    } else {
        W::NewBelowMany.say(locale, &[("count", &n.to_string())])
    }
}

#[must_use]
pub(crate) fn earlier(locale: Locale, n: usize) -> String {
    W::LoadEarlier.say(locale, &[("count", &n.to_string())])
}
