//! The approvals page's words, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::{Decision, Lasting, RecentApproval, RecentOutcome, Widening};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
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
        Allow,
        AllowSession,
        AllowAlways,
        Deny,
        DenyWithReason,
        Reason,
        ReasonPlaceholder,
        SendDeny,
        Cancel,
        ConfirmAllow,
        WidensTitle,
        WidensNext,
        GrantRead,
        GrantWrite,
        GrantNetwork,
        AskedBy,
        HeldBy,
        AskedWhen,
        Request,
        NotSent,
        StillWaiting,
        Gone,
        Sending,
        Loading,
        EmptyTitle,
        EmptyNext,
        Expired,
        ByWho,
        NotHere,
        StaleSince,
        Refresh,
        WaitingCount,
        RowSaid,
        Decided,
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

const fn decision(decision: Decision) -> ApprovalWords {
    match decision {
        Decision::Allowed => ApprovalWords::Allowed,
        Decision::AllowedForSession => ApprovalWords::AllowedForSession,
        Decision::AllowedAlways => ApprovalWords::AllowedAlways,
        Decision::Denied => ApprovalWords::Denied,
    }
}

#[must_use]
pub(crate) fn outcome(locale: Locale, outcome: RecentOutcome) -> String {
    let by = |key: ApprovalWords, d: Decision| {
        key.say(locale, &[("decision", decision(d).text(locale))])
    };
    match outcome {
        RecentOutcome::Decided(d) => by(ApprovalWords::ByYou, d),
        RecentOutcome::DecidedElsewhere(d) => by(ApprovalWords::Elsewhere, d),
        RecentOutcome::TimedOut => word(locale, ApprovalWords::TimedOut).to_owned(),
        RecentOutcome::Expired => word(locale, ApprovalWords::Expired).to_owned(),
    }
}

// Why: a decision another person took names them; one of this person's,
// here or on another device, already says so.
#[must_use]
pub(crate) fn ended(locale: Locale, decided: &RecentApproval) -> String {
    match (&decided.by, decided.outcome) {
        (Some(who), RecentOutcome::DecidedElsewhere(d)) => ApprovalWords::ByWho.say(
            locale,
            &[("outcome", decision(d).text(locale)), ("who", who)],
        ),
        (_, outcome) => self::outcome(locale, outcome),
    }
}

#[must_use]
pub(crate) fn grant(locale: Locale, widening: &Widening) -> String {
    match widening {
        Widening::Path { path, write: false } => {
            ApprovalWords::GrantRead.say(locale, &[("path", path)])
        },
        Widening::Path { path, write: true } => {
            ApprovalWords::GrantWrite.say(locale, &[("path", path)])
        },
        Widening::Destination { host, port } => ApprovalWords::GrantNetwork.say(
            locale,
            &[("host", host), ("port", port.to_string().as_str())],
        ),
    }
}

#[must_use]
pub(crate) const fn lasting(lasting: Lasting) -> ApprovalWords {
    match lasting {
        Lasting::Session => ApprovalWords::AllowSession,
        Lasting::Always => ApprovalWords::AllowAlways,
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
