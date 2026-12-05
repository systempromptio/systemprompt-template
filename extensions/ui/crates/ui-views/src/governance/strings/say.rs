//! The governance sentences, built from the catalogue in the asked language.

use systemprompt_models::session::rules::{Action, Rule};
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::{Fix, InstanceName, SyncFailure, SyncLine};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_screens::destinations::{DestinationAdmission, NotAdmittedReason};

use super::GovernanceWords as W;
use crate::governance::{LastDecision, PolicySource};

#[must_use]
pub(crate) fn word(locale: Locale, key: W) -> &'static str {
    key.text(locale)
}

#[must_use]
pub(crate) fn covering(locale: Locale, scope: &str) -> String {
    W::Covering.say(locale, &[("scope", scope)])
}

#[must_use]
pub(crate) fn instance(name: &InstanceName) -> String {
    match name {
        InstanceName::Label(label) => label.clone(),
        InstanceName::Host(host) => host.clone(),
        InstanceName::LabelAndHost { label, host } => format!("{label} ({host})"),
    }
}

#[must_use]
pub(crate) fn stale(locale: Locale, since: Ago, cause: &str) -> String {
    W::Stale.say(
        locale,
        &[("when", ago_in(locale, since).as_str()), ("cause", cause)],
    )
}

// Why: the short ages the line and the rows roll, kept terse in every
// language so they fit beside a title.
#[must_use]
pub fn ago_in(locale: Locale, ago: Ago) -> String {
    let counted = |key: W, n: u32| key.say(locale, &[("count", n.to_string().as_str())]);
    match ago {
        Ago::JustNow => W::AgoNow.text(locale).to_owned(),
        Ago::Minutes(n) => counted(W::AgoMinutes, n),
        Ago::Hours(n) => counted(W::AgoHours, n),
        Ago::Days(1) => W::AgoYesterday.text(locale).to_owned(),
        Ago::Days(n) => counted(W::AgoDays, n),
    }
}

#[must_use]
pub(crate) fn failure(locale: Locale, kind: SyncFailure) -> &'static str {
    let key = match kind {
        SyncFailure::Unreachable => W::FailUnreachable,
        SyncFailure::RateLimited => W::FailRateLimited,
        SyncFailure::Refused => W::FailRefused,
        SyncFailure::KeyChanged => W::FailKeyChanged,
        SyncFailure::BadSignature => W::FailBadSignature,
        SyncFailure::Stale => W::FailStale,
        SyncFailure::Invalid => W::FailInvalid,
        SyncFailure::Insecure => W::FailInsecure,
        SyncFailure::Service => W::FailService,
        SyncFailure::HostWithheld => W::FailHostWithheld,
        SyncFailure::HostNotEnabledForUser => W::FailNotEnabled,
    };
    key.text(locale)
}

// Why: the short words the line rolls; the cause of a failure is said in
// full by the label and the inspector, not squeezed into the line.
#[must_use]
pub(crate) fn sync(locale: Locale, line: SyncLine) -> String {
    let when = |key: W, ago: Ago| key.say(locale, &[("when", ago_in(locale, ago).as_str())]);
    let fixed = |key: W| key.text(locale).to_owned();
    match line {
        SyncLine::SignedOut => fixed(W::SignedOut),
        SyncLine::Inactive => fixed(W::Inactive),
        SyncLine::NoSync => fixed(W::NoSync),
        SyncLine::Waiting => fixed(W::Waiting),
        SyncLine::Syncing => fixed(W::Syncing),
        SyncLine::Synced { ago } => when(W::Synced, ago),
        SyncLine::Failed { ago, .. } => when(W::SyncFailed, ago),
    }
}

#[must_use]
pub(crate) fn sync_label(locale: Locale, line: SyncLine) -> String {
    match line {
        SyncLine::Failed { kind, .. } => {
            format!("{}: {}", sync(locale, line), failure(locale, kind))
        },
        _ => sync(locale, line),
    }
}

#[must_use]
pub(crate) fn source_in(locale: Locale, source: PolicySource) -> &'static str {
    source_key(source).text(locale)
}

#[must_use]
pub(super) const fn source_key(source: PolicySource) -> W {
    match source {
        PolicySource::Instance => W::SourceInstance,
        PolicySource::Organisation => W::SourceOrganisation,
        PolicySource::User => W::SourceUser,
        PolicySource::Project => W::SourceProject,
        PolicySource::Default => W::SourceDefault,
    }
}

#[must_use]
pub(crate) const fn action_key(action: Action) -> W {
    match action {
        Action::Allow => W::Allow,
        Action::Ask => W::Ask,
        Action::Deny => W::Deny,
    }
}

#[must_use]
pub(crate) fn action_in(locale: Locale, action: Action) -> &'static str {
    action_key(action).text(locale)
}

#[must_use]
pub(crate) fn scope(locale: Locale, rule: &Rule) -> String {
    let pattern = rule.pattern.trim();
    let permission = ("permission", rule.permission.as_str());
    // Why: a decision recorded without a pattern names the tool alone; the
    // matching clause with nothing after it read as a broken sentence.
    if pattern.is_empty() {
        W::ScopeBare.say(locale, &[permission])
    } else if pattern == "*" {
        W::ScopeEvery.say(locale, &[permission])
    } else {
        W::ScopeMatching.say(locale, &[permission, ("pattern", pattern)])
    }
}

#[must_use]
pub(crate) fn rule_label(locale: Locale, rule: &Rule, source: PolicySource) -> String {
    W::RuleLabel.say(
        locale,
        &[
            ("action", action_in(locale, rule.action)),
            ("scope", scope(locale, rule).as_str()),
            ("source", source_in(locale, source)),
        ],
    )
}

#[must_use]
pub(crate) fn decided(locale: Locale, action: Action) -> &'static str {
    let key = match action {
        Action::Allow => W::Allowed,
        Action::Ask => W::Asked,
        Action::Deny => W::Denied,
    };
    key.text(locale)
}

// Why: where a rule is set, as the middle of a sentence.
fn source_phrase(locale: Locale, source: PolicySource) -> &'static str {
    let key = match source {
        PolicySource::Instance => W::PhraseInstance,
        PolicySource::Organisation => W::PhraseOrganisation,
        PolicySource::User => W::PhraseUser,
        PolicySource::Project => W::PhraseProject,
        PolicySource::Default => W::PhraseDefault,
    };
    key.text(locale)
}

// Why: a denial in plain words: what is blocked and where the rule lives,
// never the rule's raw permission and pattern.
#[must_use]
pub(crate) fn denial(locale: Locale, rule: &Rule, source: PolicySource) -> String {
    W::Denial.say(
        locale,
        &[
            ("source", source_phrase(locale, source)),
            ("scope", scope(locale, rule).as_str()),
        ],
    )
}

#[must_use]
pub(crate) fn last_decision(locale: Locale, last: &LastDecision) -> String {
    let verb = match last.action {
        Action::Allow => W::LastAllowed,
        Action::Ask => W::LastAsked,
        Action::Deny => W::LastDenied,
    };
    W::LastDecision.say(
        locale,
        &[
            ("tool", last.tool.as_str()),
            ("verb", verb.text(locale)),
            ("when", ago_in(locale, last.ago).as_str()),
        ],
    )
}

#[must_use]
pub(crate) fn fix(locale: Locale, fix: Fix) -> &'static str {
    let key = match fix {
        Fix::SyncNow | Fix::Wait => W::FixSyncNow,
        Fix::SignIn => W::FixSignIn,
        Fix::ReviewKey => W::FixReviewKey,
        Fix::AskAdministrator => W::FixAskAdministrator,
    };
    key.text(locale)
}

// Why: an unadmitted destination says why in one line, not a page.
#[must_use]
pub(crate) fn not_admitted(
    locale: Locale,
    admission: DestinationAdmission,
) -> Option<&'static str> {
    let key = match admission {
        DestinationAdmission::Admitted | DestinationAdmission::Unstated => return None,
        DestinationAdmission::NotAdmitted(NotAdmittedReason::HarnessWithheld) => {
            W::NotAdmittedHarness
        },
        DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted) => {
            W::NotAdmittedExtension
        },
    };
    Some(key.text(locale))
}
