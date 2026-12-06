//! Every word the knowledge view shows, one table per language, so the view
//! bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum KnowledgeWords {
        Knowledge,
        Description,
        Back,
        AllFolders,
        Tree,
        Loading,
        EmptyTitle,
        EmptyLine,
        EmptyFolder,
        DeniedTitle,
        Denied,
        NextDenied,
        DocumentDenied,
        Unavailable,
        NextLoad,
        Retry,
        Choose,
        DocLoading,
        Document,
        NotTranslated,
        Languages,
        Access,
        YourAccess,
        NoLevel,
        ReadOnly,
        ManageAccess,
        Person,
        Through,
        Truncated,
        NodeLabel,
        LanguageEn,
        LanguageEs,
        LanguageFr,
        LanguageNl,
        CmdOpen,
        CmdOpenNode,
    }
}

impl Catalogue for KnowledgeWords {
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
pub(crate) fn knowledge_command(locale: Locale) -> &'static str {
    KnowledgeWords::CmdOpen.text(locale)
}

#[must_use]
pub(crate) fn language(shown_in: Locale, of: Locale) -> &'static str {
    let key = match of {
        Locale::En => KnowledgeWords::LanguageEn,
        Locale::Es => KnowledgeWords::LanguageEs,
        Locale::Fr => KnowledgeWords::LanguageFr,
        Locale::Nl => KnowledgeWords::LanguageNl,
    };
    key.text(shown_in)
}

#[must_use]
pub(crate) fn languages(shown_in: Locale, of: &[Locale]) -> String {
    of.iter()
        .map(|l| language(shown_in, *l))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::KnowledgeWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<KnowledgeWords>();
    }
}
