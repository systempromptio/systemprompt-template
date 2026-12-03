//! Every word settings shows, one table per language, so the view bodies
//! hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};

use super::{CatalogSource, ServerState};
use crate::governance::PolicySource;

mod en;
mod es;
mod fr;
mod nl;

pub(crate) mod look;

pub(crate) use look::LookWords;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum Words {
        Settings,
        Sections,
        Back,
        Saving,
        RolledBack,
        NextSave,
        Retry,
        Unavailable,
        Address,
        User,
        Organisation,
        Switch,
        SignOut,
        ActingTitle,
        ActingBadgeOn,
        ActingRenewing,
        ActingOn,
        ActingSoon,
        ActingRenew,
        ActingCancel,
        Fact,
        DefaultModel,
        NoModels,
        ModelLabel,
        Rules,
        NoRules,
        Remove,
        AddTitle,
        Permission,
        PermissionHint,
        Pattern,
        PatternHint,
        Action,
        Add,
        PermissionEmpty,
        PermissionSpaces,
        PatternEmpty,
        Duplicate,
        RuleLabel,
        Servers,
        NoServers,
        DefaultAgent,
        Subagents,
        NoAgents,
        Skills,
        NoSkills,
        NoDescription,
        SourceInstance,
        SourceProject,
        SourceBuiltIn,
        Connecting,
        ConnectedOne,
        ConnectedOther,
        CouldNotStart,
        NeedsSignIn,
        TurnedOff,
        ServerFailed,
        Listed,
        Push,
        PushAbout,
        NoPush,
        Search,
        SearchHint,
        NoMatch,
        ShortcutLabel,
        Version,
        Build,
        Core,
        Copy,
        CmdSignOut,
        CmdModel,
        CmdAgent,
        CmdAction,
        CmdAdd,
        CmdRemove,
        CmdTheme,
        CmdBrand,
        CmdRetry,
        CmdBack,
        CmdOpen,
        ManagedPolicy,
        ManagedProject,
        ManagedUser,
        ManagedDefault,
        GroupWindow,
        GroupConversation,
        GroupComposer,
        GroupBrain,
        GroupDrive,
        GroupGovernance,
        GroupInbox,
        GroupSignIn,
        GroupApprovals,
        GroupAgents,
        GroupStartRun,
        GroupCancelRun,
        GroupSchedules,
        GroupArtifact,
    }
}

impl Catalogue for Words {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

const TOOLS: Plural<Words> = Plural::new(Words::ConnectedOne, Words::ConnectedOther);

#[must_use]
pub(crate) fn fact(l: Locale, name: &str, value: &str) -> String {
    Words::Fact.say(l, &[("name", name), ("value", value)])
}

// Why: the row says how the person's session stands: renewing, ending
// within a day, or on until its end.
#[must_use]
pub(crate) fn acting(l: Locale, a: &super::ActingAs) -> String {
    if a.renewing {
        return Words::ActingRenewing.text(l).to_owned();
    }
    let key = if a.soon {
        Words::ActingSoon
    } else {
        Words::ActingOn
    };
    key.say(l, &[("person", &a.person), ("time", &a.until)])
}

#[must_use]
pub(crate) fn duplicate(l: Locale, permission: &str, pattern: &str) -> String {
    Words::Duplicate.say(l, &[("permission", permission), ("pattern", pattern)])
}

#[must_use]
pub(crate) fn source_word(l: Locale, source: CatalogSource) -> &'static str {
    match source {
        CatalogSource::Instance => Words::SourceInstance,
        CatalogSource::Project => Words::SourceProject,
        CatalogSource::BuiltIn => Words::SourceBuiltIn,
    }
    .text(l)
}

#[must_use]
pub(crate) fn server_state(l: Locale, state: &ServerState) -> String {
    let key = match state {
        ServerState::Connecting => Words::Connecting,
        ServerState::Connected { tools } => {
            let count = u64::try_from(*tools).unwrap_or(u64::MAX);
            return TOOLS.say(l, count, &[]);
        },
        ServerState::Failed { .. } => Words::CouldNotStart,
        ServerState::NeedsSignIn => Words::NeedsSignIn,
        ServerState::Disabled => Words::TurnedOff,
    };
    key.text(l).to_owned()
}

#[must_use]
pub(crate) fn listed(l: Locale, name: &str, source: CatalogSource, what: &str) -> String {
    let source = source_word(l, source);
    Words::Listed.say(l, &[("name", name), ("source", source), ("what", what)])
}

#[must_use]
pub(crate) fn model(l: Locale, name: &str, provider: &str) -> String {
    Words::ModelLabel.say(l, &[("name", name), ("provider", provider)])
}

// Why: a rule this window cannot remove says where it is set, which is
// why, and where it is changed instead.
#[must_use]
pub(crate) fn managed(l: Locale, source: PolicySource) -> &'static str {
    match source {
        PolicySource::Instance | PolicySource::Organisation => Words::ManagedPolicy,
        PolicySource::Project => Words::ManagedProject,
        PolicySource::User => Words::ManagedUser,
        PolicySource::Default => Words::ManagedDefault,
    }
    .text(l)
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::{LookWords, Words};

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<Words>();
        assert_parity::<LookWords>();
    }
}
