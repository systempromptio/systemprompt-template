//! The approvals page's words, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::RecentOutcome;
use crate::transcript::ApprovalDecision;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// The words the approvals page draws.
    pub(crate) enum ApprovalWords {
        Approvals,
        List,
        Waiting,
        Recent,
        Empty,
        Unavailable,
        Retry,
        LapsesNow,
        LapsesMinutes,
        LapsesHours,
        Allowed,
        AllowedForSession,
        AllowedAlways,
        Denied,
        ByYou,
        Elsewhere,
        TimedOut,
        WaitingLabel,
        CmdOpen,
        CmdReload,
    }
}

impl Catalogue for ApprovalWords {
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
pub(crate) fn word(locale: Locale, key: ApprovalWords) -> &'static str {
    key.text(locale)
}

const MS_PER_MINUTE: i64 = 60_000;
const MINUTES_PER_HOUR: i64 = 60;

#[must_use]
pub(crate) fn lapses(locale: Locale, ms: i64) -> String {
    let minutes = (ms.max(0) + MS_PER_MINUTE - 1) / MS_PER_MINUTE;
    match minutes {
        0 => word(locale, ApprovalWords::LapsesNow).to_owned(),
        1..MINUTES_PER_HOUR => {
            ApprovalWords::LapsesMinutes.say(locale, &[("count", minutes.to_string().as_str())])
        },
        _ => ApprovalWords::LapsesHours.say(
            locale,
            &[
                ("hours", (minutes / MINUTES_PER_HOUR).to_string().as_str()),
                ("minutes", (minutes % MINUTES_PER_HOUR).to_string().as_str()),
            ],
        ),
    }
}

const fn decision(decision: ApprovalDecision) -> ApprovalWords {
    match decision {
        ApprovalDecision::Allowed => ApprovalWords::Allowed,
        ApprovalDecision::AllowedForSession => ApprovalWords::AllowedForSession,
        ApprovalDecision::AllowedAlways => ApprovalWords::AllowedAlways,
        ApprovalDecision::Denied => ApprovalWords::Denied,
    }
}

#[must_use]
pub(crate) fn outcome(locale: Locale, outcome: RecentOutcome) -> String {
    let by = |key: ApprovalWords, d: ApprovalDecision| {
        key.say(locale, &[("decision", decision(d).text(locale))])
    };
    match outcome {
        RecentOutcome::Decided(d) => by(ApprovalWords::ByYou, d),
        RecentOutcome::DecidedElsewhere(d) => by(ApprovalWords::Elsewhere, d),
        RecentOutcome::TimedOut => word(locale, ApprovalWords::TimedOut).to_owned(),
    }
}

#[must_use]
pub(crate) fn waiting_label(locale: Locale, tool: &str, agent: &str) -> String {
    ApprovalWords::WaitingLabel.say(locale, &[("tool", tool), ("agent", agent)])
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::locale::Locale;
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::{ApprovalWords, lapses};

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ApprovalWords>();
    }

    #[test]
    fn a_lapse_reads_in_minutes_then_hours() {
        assert_eq!(lapses(Locale::En, 0), "Lapses now");
        assert_eq!(lapses(Locale::En, 90_000), "Lapses in 2 min");
        assert_eq!(lapses(Locale::Nl, 3_900_000), "Verloopt over 1 u 5 min");
    }
}
