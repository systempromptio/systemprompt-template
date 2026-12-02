//! Every word the credentials pane shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the credentials pane draws.
    pub(crate) enum CredentialsWords {
        Title,
        Description,
        Saved,
        Empty,
        Loading,
        Offline,
        Refused,
        Failed,
        Retry,
        Managed,
        ManagedHint,
        Add,
        Kind,
        TypeGit,
        TypeGitHint,
        TypeMcp,
        TypeMcpHint,
        TypeUrl,
        TypeUrlHint,
        TypeGeneric,
        TypeGenericHint,
        Label,
        LabelHint,
        Secret,
        SecretHint,
        Save,
        Saving,
        Close,
        Revoke,
        RevokeTitle,
        RevokeText,
        ReplaceTitle,
        ReplaceText,
        Replace,
        Keep,
        ExistsOther,
        Expired,
        Missing,
        Renew,
        Grant,
        GrantTitle,
        GrantNone,
        UsedBy,
        Unused,
        Fault,
        NameEmpty,
        NameLong,
        NameStart,
        NameChars,
        ValueEmpty,
        ValueLong,
        ValueSpaces,
        ValueUrl,
        ValueShort,
        CmdAdd,
        CmdCloseAdd,
        CmdGit,
        CmdSave,
        CmdReplace,
        CmdRevoke,
        CmdConfirmRevoke,
        CmdRenew,
        CmdGrant,
        CmdGrantTo,
        CmdDismiss,
        CmdRetry,
    }
}

impl Catalogue for CredentialsWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(crate) fn one(
    word: CredentialsWords,
    locale: Locale,
    (name, value): (&'static str, &str),
) -> String {
    word.say(locale, &[(name, value)])
}

#[cfg(test)]
mod tests {
    use super::CredentialsWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<CredentialsWords>();
    }
}
