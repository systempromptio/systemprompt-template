//! The transcript's sentences that carry a figure, a name or a choice, each
//! said in the reader's language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::TranscriptWords as W;
use super::counts::{figure, grouped};
use crate::transcript::{ApprovalDecision, ReplyFigures};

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

// Why: a streaming thought counts whole seconds, as DynWork's working pill
// does (patch 5).
#[must_use]
pub(crate) fn thinking_for(locale: Locale, ms: i64) -> String {
    W::ReasoningFor.say(locale, &[("seconds", &(ms.max(0) / 1000).to_string())])
}

// Why: units are symbols in every language; only the decimal mark moves.
// Past a minute the figure is whole minutes and seconds, and a negative
// span (a clock skew in core's stamps) reads as none.
#[must_use]
pub(crate) fn duration(locale: Locale, ms: i64) -> String {
    let ms = ms.max(0);
    if ms < 1000 {
        return format!("{ms} ms");
    }
    if ms >= 60_000 {
        let seconds = ms / 1000;
        return format!("{} min {} s", seconds / 60, seconds % 60);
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

// Why: a reply's caption, its figures in the order they happened: the first
// token, the whole reply, then what went in and came out. `exact` spells
// every count in full for the tooltip and the accessible name.
#[must_use]
pub(crate) fn reply_figures(locale: Locale, f: &ReplyFigures, exact: bool) -> String {
    let count = |n: u64| {
        if exact {
            grouped(locale, n)
        } else {
            figure(locale, n)
        }
    };
    let mut said = Vec::new();
    if let Some(ms) = f.first_ms {
        said.push(W::UsageFirst.say(locale, &[("time", &duration(locale, ms))]));
    }
    if let Some(ms) = f.took_ms {
        said.push(duration(locale, ms));
    }
    if f.has_tokens() {
        let input = count(f.input);
        said.push(if f.cached > 0 {
            W::UsageInCached.say(locale, &[("count", &input), ("cached", &count(f.cached))])
        } else {
            W::UsageIn.say(locale, &[("count", &input)])
        });
        said.push(W::UsageOut.say(locale, &[("count", &count(f.output))]));
    }
    said.join(SEPARATOR)
}

const SEPARATOR: &str = " \u{b7} ";

#[cfg(test)]
mod tests {
    use super::{duration, reply_figures};
    use crate::transcript::ReplyFigures;
    use systemprompt_ui_components::locale::Locale;

    const FULL: ReplyFigures = ReplyFigures {
        first_ms: Some(820),
        took_ms: Some(12_340),
        input: 21_034,
        cached: 18_000,
        output: 412,
    };

    #[test]
    fn a_caption_says_its_figures_in_the_order_they_happened() {
        assert_eq!(
            reply_figures(Locale::En, &FULL, false),
            "820 ms to first token \u{b7} 12.3 s \u{b7} 21.0k in (18.0k cached) \u{b7} 412 out"
        );
        assert_eq!(
            reply_figures(Locale::En, &FULL, true),
            "820 ms to first token \u{b7} 12.3 s \u{b7} 21,034 in (18,000 cached) \u{b7} 412 out"
        );
        assert_eq!(
            reply_figures(Locale::Fr, &FULL, false),
            "premier jeton en 820 ms \u{b7} 12,3 s \u{b7} 21,0k en entr\u{e9}e (18,0k en cache) \u{b7} 412 en sortie"
        );
    }

    #[test]
    fn a_figure_the_data_lacks_is_left_unsaid() {
        let no_first = ReplyFigures {
            first_ms: None,
            cached: 0,
            ..FULL
        };
        assert_eq!(
            reply_figures(Locale::En, &no_first, false),
            "12.3 s \u{b7} 21.0k in \u{b7} 412 out"
        );
        let time_only = ReplyFigures {
            took_ms: Some(900),
            ..ReplyFigures::default()
        };
        assert_eq!(reply_figures(Locale::Nl, &time_only, false), "900 ms");
        assert_eq!(
            reply_figures(Locale::En, &ReplyFigures::default(), true),
            ""
        );
    }

    #[test]
    fn a_duration_moves_to_minutes_and_never_reads_negative() {
        assert_eq!(duration(Locale::En, -5), "0 ms");
        assert_eq!(duration(Locale::Fr, 12_340), "12,3 s");
        assert_eq!(duration(Locale::En, 720_000), "12 min 0 s");
        assert_eq!(duration(Locale::Nl, 75_500), "1 min 15 s");
    }
}
