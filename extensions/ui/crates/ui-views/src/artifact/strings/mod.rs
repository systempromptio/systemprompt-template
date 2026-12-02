//! Every word the working pane shows that is not the agent's, one table per
//! language, so the view bodies hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};

use super::model::ArtifactKind;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the working pane draws.
    pub(crate) enum ArtifactWords {
        Pane,
        Submit,
        Required,
        NotANumber,
        CopyTable,
        EmptyTable,
        EmptyList,
        EmptyChart,
        EmptyText,
        Done,
        NotDone,
        Yes,
        No,
        KindText,
        KindTable,
        KindList,
        KindChart,
        KindForm,
        Version,
        RowOne,
        RowOther,
        CmdSubmit,
        CmdCopyTable,
    }
}

impl Catalogue for ArtifactWords {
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
pub(crate) fn kind(locale: Locale, kind: ArtifactKind) -> &'static str {
    let key = match kind {
        ArtifactKind::Text => ArtifactWords::KindText,
        ArtifactKind::Table => ArtifactWords::KindTable,
        ArtifactKind::List => ArtifactWords::KindList,
        ArtifactKind::Chart => ArtifactWords::KindChart,
        ArtifactKind::Form => ArtifactWords::KindForm,
    };
    key.text(locale)
}

#[must_use]
pub(crate) fn version(locale: Locale, n: u32) -> String {
    ArtifactWords::Version.say(locale, &[("n", &n.to_string())])
}

#[must_use]
pub(crate) fn rows(locale: Locale, n: usize) -> String {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    Plural::new(ArtifactWords::RowOne, ArtifactWords::RowOther).say(locale, n, &[])
}

#[cfg(test)]
mod tests {
    use super::ArtifactWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ArtifactWords>();
    }
}
