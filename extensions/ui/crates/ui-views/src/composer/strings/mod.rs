//! Every word the composer shows, one table per language, so the view bodies
//! hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum ComposerWords {
        Composer,
        Message,
        Placeholder,
        PlaceholderStreaming,
        Send,
        Sending,
        Stop,
        Stopping,
        Stopped,
        NotDone,
        Attach,
        Attachments,
        NoModel,
        Model,
        Greeting,
        Suggestions,
        Dictate,
        StopDictation,
        Listening,
        Heard,
        UploadOpening,
        Uploading,
        Uploaded,
        Remove,
        KindImage,
        KindPdf,
        KindFile,
        Bytes,
        NoGit,
        NoGitLabel,
        Context,
        Project,
        Branch,
        Agent,
        TokensShort,
        TokensFew,
        TokensLabel,
        PaletteModel,
        PaletteSuggestion,
        PaletteDictate,
        PaletteCommands,
        PaletteMentions,
        PaletteCommand,
        PaletteMention,
        PalettePaste,
        EffortChip,
        EffortLabel,
        EffortLevels,
        EffortDefault,
        EffortLow,
        EffortMedium,
        EffortHigh,
        EffortMax,
        PaletteEffort,
        PaletteEffortLevel,
        PastedFile,
    }
}

impl Catalogue for ComposerWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

// Why: es, fr and nl write a decimal comma.
const fn point(locale: Locale) -> char {
    match locale {
        Locale::En => '.',
        Locale::Es | Locale::Fr | Locale::Nl => ',',
    }
}

#[must_use]
pub(crate) fn tenths(locale: Locale, tenths: u64) -> String {
    format!("{}{}{}", tenths / 10, point(locale), tenths % 10)
}

#[must_use]
pub(crate) fn heard(locale: Locale, words: &str) -> String {
    ComposerWords::Heard.say(locale, &[("words", words.trim())])
}

// Why: sent of total in whole kilobytes, so the figure moves as it uploads
// without a figure per byte.
#[must_use]
pub(crate) fn uploading(locale: Locale, sent: u64, total: u64) -> String {
    let kb = |n: u64| n.div_ceil(1024).to_string();
    ComposerWords::Uploading.say(locale, &[("sent", &kb(sent)), ("total", &kb(total))])
}

// Why: the meter's words, labelled and short at every size (thousands
// with one decimal), so the action row never shows a bare figure; the exact
// count is the tooltip's.
#[must_use]
pub(crate) fn tokens(locale: Locale, n: u64) -> String {
    if n >= 1_000 {
        let amount = tenths(locale, n / 100);
        ComposerWords::TokensShort.say(locale, &[("amount", &amount)])
    } else {
        ComposerWords::TokensFew.say(locale, &[("count", &n.to_string())])
    }
}

#[must_use]
pub(crate) fn tokens_label(locale: Locale, n: u64) -> String {
    let exact = crate::transcript::tokens_words(locale, n);
    ComposerWords::TokensLabel.say(locale, &[("tokens", &exact)])
}

#[cfg(test)]
mod tests {
    use super::ComposerWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ComposerWords>();
    }
}
