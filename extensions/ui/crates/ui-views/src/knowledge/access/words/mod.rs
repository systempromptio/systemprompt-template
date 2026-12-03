//! Every word the knowledge access panel shows, one table per language,
//! so the view bodies hold none. `DynWork` calls the knowledge base Brain,
//! and these keep its words.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the knowledge access panel draws.
    pub(crate) enum AccessWords {
        Title,
        LedeDocument,
        LedeSpace,
        Mirror,
        LevelNone,
        LevelRead,
        LevelWrite,
        LevelManage,
        Inherited,
        Explicit,
        FromSpace,
        FromDoc,
        FromThisSpace,
        KindUser,
        KindRole,
        KindGroup,
        LevelOf,
        Revoke,
        Explain,
        ExplainOf,
        AddPerson,
        AddRole,
        AddGroup,
        AddKind,
        AddField,
        Add,
        Pending,
        Failed,
        Dismiss,
        Empty,
        Grants,
        Loading,
        Offline,
        RefusedTitle,
        RefusedCause,
        RefusedNext,
        FailedTitle,
        FailedNext,
        Retry,
        ReadOnly,
        Inherit,
        InheritHint,
        InheritOffTitle,
        InheritOffText,
        InheritCopy,
        InheritEmpty,
        Cancel,
        ExplainNone,
        ExplainLevel,
        ExplainStep,
        ViaOwn,
        ViaInherited,
        ViaRole,
        ViaGroup,
        ViaOwner,
        ViaAdmin,
        ViaCut,
        Close,
        CmdRetry,
        CmdLevels,
        CmdSetLevel,
        CmdRevoke,
        CmdKinds,
        CmdAdd,
        CmdInheritOn,
        CmdInheritOff,
        CmdCancelInherit,
        CmdExplain,
        CmdCloseExplain,
        CmdDismiss,
    }
}

impl Catalogue for AccessWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AccessWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<AccessWords>();
    }
}
