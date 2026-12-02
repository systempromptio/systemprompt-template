//! Every word the governance views show, so the view bodies hold none.

use systemprompt_screens::config::{Action, Rule};
use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_screens::governance::{Ago, Fix, InstanceName, SyncFailure, SyncLine};

use super::{LastDecision, PolicySource};

pub(crate) const LINE: &str = "Governance";
pub(crate) const DETAIL: &str = "Governance for this session";
pub(crate) const RULES: &str = "Rules for this session";
pub(crate) const DECISIONS: &str = "Recent decisions";
pub(crate) const NO_RULES: &str = "No rules of your own; the instance default applies.";
pub(crate) const NO_DECISIONS: &str = "No decisions yet.";
pub const ASK_ACCESS: &str = "Ask for access";
pub(crate) const LOADING: &str = "Loading";
pub(crate) const RETRY: &str = "Try again";
pub(crate) const UNAVAILABLE: &str = "Governance unavailable";
pub(crate) const NEXT_LOAD: &str = "Check the connection, then try again.";
pub(crate) const REFUSED_TITLE: &str = "Blocked by policy";
pub(crate) const NEXT_ASK: &str =
    "Ask for access and an administrator sees the rule and the scope.";

#[must_use]
pub(crate) fn covering(scope: &str) -> String {
    format!("It covers {scope}.")
}
pub(crate) const INSTANCE: &str = "Instance";

#[must_use]
pub(crate) fn instance(name: &InstanceName) -> String {
    match name {
        InstanceName::Label(label) => label.clone(),
        InstanceName::Host(host) => host.clone(),
        InstanceName::LabelAndHost { label, host } => format!("{label} ({host})"),
    }
}

#[must_use]
pub(crate) fn stale(since: Ago, cause: &str) -> String {
    format!("Last updated {}. {cause}", ago_words(since))
}

#[must_use]
pub fn ago_words(ago: Ago) -> String {
    match ago {
        Ago::JustNow => "just now".to_owned(),
        Ago::Minutes(n) => format!("{n} min ago"),
        Ago::Hours(n) => format!("{n} h ago"),
        Ago::Days(1) => "yesterday".to_owned(),
        Ago::Days(n) => format!("{n} days ago"),
    }
}

#[must_use]
pub(crate) const fn failure(kind: SyncFailure) -> &'static str {
    match kind {
        SyncFailure::Unreachable => "the instance is unreachable",
        SyncFailure::RateLimited => "the instance asked to slow down",
        SyncFailure::Refused => "the instance refused the sign-in",
        SyncFailure::KeyChanged => "the instance's signing key changed",
        SyncFailure::BadSignature => "the policy's signature did not verify",
        SyncFailure::Stale => "the policy is older than the one applied",
        SyncFailure::Invalid => "the policy could not be read",
        SyncFailure::Insecure => "the connection is not secure",
        SyncFailure::Service => "the instance had a problem",
        SyncFailure::HarnessHostWithheld => "the instance does not serve the desktop app",
        SyncFailure::HarnessNotEnabledForUser => "the desktop app is not enabled for this account",
    }
}

// Why: the short words the line rolls; the cause of a failure is said in
// full by the label and the inspector, not squeezed into the line.
#[must_use]
pub(crate) fn sync(line: SyncLine) -> String {
    match line {
        SyncLine::SignedOut => "Signed out".to_owned(),
        SyncLine::Inactive => "Not active".to_owned(),
        SyncLine::NoSync => "Sync off".to_owned(),
        SyncLine::Waiting => "Waiting to sync".to_owned(),
        SyncLine::Syncing => "Syncing".to_owned(),
        SyncLine::Synced { ago } => format!("Synced {}", ago_words(ago)),
        SyncLine::Failed { ago, .. } => format!("Sync failed {}", ago_words(ago)),
    }
}

#[must_use]
pub(crate) fn sync_label(line: SyncLine) -> String {
    match line {
        SyncLine::Failed { kind, .. } => format!("{}: {}", sync(line), failure(kind)),
        _ => sync(line),
    }
}

#[must_use]
pub const fn source(source: PolicySource) -> &'static str {
    match source {
        PolicySource::Instance => "Instance policy",
        PolicySource::Organisation => "Organisation policy",
        PolicySource::User => "Your settings",
        PolicySource::Project => "Project settings",
        PolicySource::Default => "Default",
    }
}

#[must_use]
pub const fn action_word(action: Action) -> &'static str {
    match action {
        Action::Allow => "Allow",
        Action::Ask => "Ask",
        Action::Deny => "Deny",
    }
}

#[must_use]
pub(crate) fn scope(rule: &Rule) -> String {
    let pattern = rule.pattern.trim();
    // Why: a decision recorded without a pattern names the tool alone; the
    // matching clause with nothing after it read as a broken sentence.
    if pattern.is_empty() {
        format!("{} calls", rule.permission)
    } else if pattern == "*" {
        format!("every {} call", rule.permission)
    } else {
        format!("{} calls matching {pattern}", rule.permission)
    }
}

#[must_use]
pub(crate) fn rule_label(rule: &Rule, source: PolicySource) -> String {
    format!(
        "{}: {}, from {}",
        action_word(rule.action),
        scope(rule),
        self::source(source)
    )
}

#[must_use]
pub(crate) const fn decided(action: Action) -> &'static str {
    match action {
        Action::Allow => "Allowed",
        Action::Ask => "Asked",
        Action::Deny => "Denied",
    }
}

// Why: where a rule is set, as the middle of a sentence.
#[must_use]
pub(crate) const fn source_phrase(source: PolicySource) -> &'static str {
    match source {
        PolicySource::Instance => "the instance policy",
        PolicySource::Organisation => "the organisation policy",
        PolicySource::User => "your settings",
        PolicySource::Project => "the project settings",
        PolicySource::Default => "the default policy",
    }
}

// Why: a denial in plain words: what is blocked and where the rule lives,
// never the rule's raw permission and pattern.
#[must_use]
pub(crate) fn denial(rule: &Rule, source: PolicySource) -> String {
    format!(
        "A rule in {} blocks {}.",
        source_phrase(source),
        scope(rule)
    )
}

#[must_use]
pub(crate) fn last_decision(last: &LastDecision) -> String {
    let verb = match last.action {
        Action::Allow => "allowed",
        Action::Ask => "asked first",
        Action::Deny => "denied",
    };
    format!("{} {verb}, {}", last.tool, ago_words(last.ago))
}

#[must_use]
pub(crate) const fn fix(fix: Fix) -> &'static str {
    match fix {
        Fix::SyncNow | Fix::Wait => "Sync now",
        Fix::SignIn => "Sign in again",
        Fix::ReviewKey => "Review the key",
        Fix::AskAdministrator => "Ask an administrator",
    }
}

// Why: an unadmitted destination says why in one line, not a page.
#[must_use]
pub(crate) const fn not_admitted(admission: DestinationAdmission) -> Option<&'static str> {
    match admission {
        DestinationAdmission::Admitted | DestinationAdmission::Unstated => None,
        DestinationAdmission::NotAdmitted(NotAdmittedReason::HarnessWithheld) => {
            Some("This instance does not serve this app; an administrator can enable it.")
        },
        DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted) => {
            Some("This instance has no governance extension; an administrator can enable it.")
        },
    }
}

pub(crate) const CMD_FIX: &str = "Fix the sync problem";
pub(crate) const CMD_INSTANCE: &str = "Show the instance";
pub(crate) const CMD_ASK: &str = "Ask for access to the focused decision";
pub(crate) const CMD_RULE: &str = "Open the focused rule";
pub(crate) const CMD_RULES: &str = "Open permission rules";
pub(crate) const CMD_DECISION: &str = "Open the focused decision";
pub(crate) const CMD_RETRY: &str = "Reload governance";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_denial_without_a_pattern_names_the_tool_alone() {
        let rule = Rule::new("Bash", "", Action::Deny);
        assert_eq!(
            denial(&rule, PolicySource::Instance),
            "A rule in the instance policy blocks Bash calls."
        );
        let rule = Rule::new("Bash", "git push*", Action::Deny);
        assert_eq!(
            denial(&rule, PolicySource::Instance),
            "A rule in the instance policy blocks Bash calls matching git push*."
        );
        let rule = Rule::new("Read", "*", Action::Deny);
        assert_eq!(scope(&rule), "every Read call");
    }
}
