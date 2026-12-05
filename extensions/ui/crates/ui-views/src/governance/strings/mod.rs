//! Every word the governance views show, one table per language, so the
//! view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use systemprompt_models::session::rules::Action;
use systemprompt_models::session::time::Ago;

use super::PolicySource;

mod en;
mod es;
mod fr;
mod nl;
mod say;

pub use say::ago_in;
pub(crate) use say::{
    action_in, covering, decided, denial, fix, instance, last_decision, not_admitted, rule_label,
    scope, source_in, stale, sync, sync_label, word,
};

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum GovernanceWords {
        Line,
        Summary,
        Detail,
        Rules,
        Decisions,
        NoRules,
        NoDecisions,
        AskAccess,
        Loading,
        Retry,
        Unavailable,
        NextLoad,
        RefusedTitle,
        NextAsk,
        Covering,
        Instance,
        Stale,
        AgoNow,
        AgoMinutes,
        AgoHours,
        AgoYesterday,
        AgoDays,
        FailUnreachable,
        FailRateLimited,
        FailRefused,
        FailKeyChanged,
        FailBadSignature,
        FailStale,
        FailInvalid,
        FailInsecure,
        FailService,
        FailHostWithheld,
        FailNotEnabled,
        SignedOut,
        Inactive,
        NoSync,
        Waiting,
        Syncing,
        Synced,
        SyncFailed,
        SourceInstance,
        SourceOrganisation,
        SourceUser,
        SourceProject,
        SourceDefault,
        Allow,
        Ask,
        Deny,
        ScopeBare,
        ScopeEvery,
        ScopeMatching,
        RuleLabel,
        Allowed,
        Asked,
        Denied,
        PhraseInstance,
        PhraseOrganisation,
        PhraseUser,
        PhraseProject,
        PhraseDefault,
        Denial,
        LastAllowed,
        LastAsked,
        LastDenied,
        LastDecision,
        FixSyncNow,
        FixSignIn,
        FixReviewKey,
        FixAskAdministrator,
        NotAdmittedHarness,
        NotAdmittedExtension,
        CmdFix,
        CmdInstance,
        CmdAsk,
        CmdRule,
        CmdRules,
        CmdDecision,
        CmdThisDecision,
        CmdRetry,
        Search,
        SearchHint,
        Filters,
        FilterAll,
        FilterSession,
        ColOutcome,
        ColCall,
        ColRule,
        ColWhen,
        NoMatches,
        CmdClearSearch,
        CmdShowAll,
        CmdShowAllowed,
        CmdShowDenied,
        CmdShowSession,
        RulesDefault,
        NoDecisionsLine,
        DecisionsEmpty,
        SetBy,
        Reason,
    }
}

impl Catalogue for GovernanceWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub const ASK_ACCESS: &str = en::text(GovernanceWords::AskAccess);

#[must_use]
pub(crate) fn ask_access(locale: Locale) -> &'static str {
    GovernanceWords::AskAccess.text(locale)
}

#[must_use]
pub fn ago_words(ago: Ago) -> String {
    ago_in(Locale::En, ago)
}

#[must_use]
pub const fn source(source: PolicySource) -> &'static str {
    en::text(say::source_key(source))
}

#[must_use]
pub const fn action_word(action: Action) -> &'static str {
    en::text(say::action_key(action))
}

#[cfg(test)]
mod tests {
    use systemprompt_models::session::rules::{Action, Rule};
    use systemprompt_ui_components::locale::Locale;
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::{GovernanceWords, PolicySource, denial, scope};

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<GovernanceWords>();
    }

    #[test]
    fn a_denial_without_a_pattern_names_the_tool_alone() {
        let en = Locale::En;
        let rule = Rule::new("Bash", "", Action::Deny);
        assert_eq!(
            denial(en, &rule, PolicySource::Instance),
            "A rule in the instance policy blocks Bash calls."
        );
        let rule = Rule::new("Bash", "git push*", Action::Deny);
        assert_eq!(
            denial(en, &rule, PolicySource::Instance),
            "A rule in the instance policy blocks Bash calls matching git push*."
        );
        let rule = Rule::new("Read", "*", Action::Deny);
        assert_eq!(scope(en, &rule), "every Read call");
        assert_eq!(scope(Locale::Fr, &rule), "chaque appel à Read");
    }
}
