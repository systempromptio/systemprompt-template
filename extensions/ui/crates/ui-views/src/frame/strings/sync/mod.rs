//! The sync line's words: how long ago, what stopped it and the fix it
//! offers, one table per language.

use systemprompt_screens::governance::{Ago, Fix, InstanceName, SyncFailure, SyncLine};

use super::FrameWords;

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word the sync line says.
    pub(crate) enum SyncWords {
        AgoNow,
        AgoMinutes,
        AgoHours,
        AgoDays,
        CauseUnreachable,
        CauseRateLimited,
        CauseRefused,
        CauseKeyChanged,
        CauseBadSignature,
        CauseStale,
        CauseInvalid,
        CauseInsecure,
        CauseService,
        CauseNoHost,
        CauseNotEnabled,
        OfflineSinceCause,
        FailedCause,
        Inactive,
        NoSync,
        Waiting,
        Syncing,
        Synced,
        OfflineSince,
        SyncFailed,
        FixRetry,
        FixSignIn,
        FixReviewKey,
        FixDetails,
        InstanceWithHost,
    }
}

impl Catalogue for SyncWords {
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
pub(crate) fn instance(locale: Locale, name: &InstanceName) -> String {
    match name {
        InstanceName::Label(label) => label.clone(),
        InstanceName::Host(host) => host.clone(),
        InstanceName::LabelAndHost { label, host } => {
            SyncWords::InstanceWithHost.say(locale, &[("label", label), ("host", host)])
        },
    }
}

fn ago(locale: Locale, ago: Ago) -> String {
    let (key, n) = match ago {
        Ago::JustNow => return SyncWords::AgoNow.text(locale).to_owned(),
        Ago::Minutes(n) => (SyncWords::AgoMinutes, n),
        Ago::Hours(n) => (SyncWords::AgoHours, n),
        Ago::Days(n) => (SyncWords::AgoDays, n),
    };
    key.say(locale, &[("count", &n.to_string())])
}

const fn cause(kind: SyncFailure) -> SyncWords {
    match kind {
        SyncFailure::Unreachable => SyncWords::CauseUnreachable,
        SyncFailure::RateLimited => SyncWords::CauseRateLimited,
        SyncFailure::Refused => SyncWords::CauseRefused,
        SyncFailure::KeyChanged => SyncWords::CauseKeyChanged,
        SyncFailure::BadSignature => SyncWords::CauseBadSignature,
        SyncFailure::Stale => SyncWords::CauseStale,
        SyncFailure::Invalid => SyncWords::CauseInvalid,
        SyncFailure::Insecure => SyncWords::CauseInsecure,
        SyncFailure::Service => SyncWords::CauseService,
        SyncFailure::HarnessHostWithheld => SyncWords::CauseNoHost,
        SyncFailure::HarnessNotEnabledForUser => SyncWords::CauseNotEnabled,
    }
}

#[must_use]
pub(crate) fn sync(locale: Locale, line: SyncLine) -> String {
    match line {
        SyncLine::Failed { kind, ago: at } => {
            let key = if kind == SyncFailure::Unreachable {
                SyncWords::OfflineSinceCause
            } else {
                SyncWords::FailedCause
            };
            key.say(
                locale,
                &[
                    ("ago", &ago(locale, at)),
                    ("cause", cause(kind).text(locale)),
                ],
            )
        },
        other => sync_short(locale, other),
    }
}

// Why: the line beside the dot in the title bar; a failure's cause is a
// sentence of its own (the banner on a compact width, the bar's tail on a
// regular one), so the short line says only that it failed and when.
#[must_use]
pub(crate) fn sync_short(locale: Locale, line: SyncLine) -> String {
    let fixed = |key: SyncWords| key.text(locale).to_owned();
    let at = |key: SyncWords, at: Ago| key.say(locale, &[("ago", &ago(locale, at))]);
    match line {
        SyncLine::SignedOut => FrameWords::SignedOut.text(locale).to_owned(),
        SyncLine::Inactive => fixed(SyncWords::Inactive),
        SyncLine::NoSync => fixed(SyncWords::NoSync),
        SyncLine::Waiting => fixed(SyncWords::Waiting),
        SyncLine::Syncing => fixed(SyncWords::Syncing),
        SyncLine::Synced { ago: when } => at(SyncWords::Synced, when),
        SyncLine::Failed {
            kind: SyncFailure::Unreachable,
            ago: when,
        } => at(SyncWords::OfflineSince, when),
        SyncLine::Failed { ago: when, .. } => at(SyncWords::SyncFailed, when),
    }
}

#[must_use]
pub(crate) fn fix(locale: Locale, fix: Fix) -> &'static str {
    match fix {
        Fix::SyncNow | Fix::Wait => SyncWords::FixRetry,
        Fix::SignIn => SyncWords::FixSignIn,
        Fix::ReviewKey => SyncWords::FixReviewKey,
        Fix::AskAdministrator => SyncWords::FixDetails,
    }
    .text(locale)
}

#[cfg(test)]
mod tests {
    use super::SyncWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<SyncWords>();
    }
}
