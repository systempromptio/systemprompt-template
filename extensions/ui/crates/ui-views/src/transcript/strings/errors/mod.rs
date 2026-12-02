//! What a reply's error and a failed send say, one table per language, so the
//! view bodies hold none.

use systemprompt_screens::store::MessageErrorKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// The words a reply's error and a failed send draw.
    pub(crate) enum ErrorWords {
        Details,
        HideDetails,
        PolicyTitle,
        NextPolicy,
        UnreachableTitle,
        NextUnreachable,
        NextGovernanceRefused,
        RuleRefused,
        NotSent,
        NextSend,
        SecretFound,
        SecretFoundIn,
        AbortedTitle,
        AbortedNext,
        AuthTitle,
        AuthNext,
        LengthTitle,
        LengthNext,
        OverflowTitle,
        OverflowNext,
        FilterTitle,
        FilterNext,
        ApiTitle,
        ApiNext,
        UnknownTitle,
        UnknownNext,
    }
}

impl Catalogue for ErrorWords {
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
pub(crate) const fn message_error(kind: MessageErrorKind) -> (ErrorWords, ErrorWords) {
    match kind {
        MessageErrorKind::Aborted => (ErrorWords::AbortedTitle, ErrorWords::AbortedNext),
        MessageErrorKind::Auth => (ErrorWords::AuthTitle, ErrorWords::AuthNext),
        MessageErrorKind::OutputLength => (ErrorWords::LengthTitle, ErrorWords::LengthNext),
        MessageErrorKind::ContextOverflow => (ErrorWords::OverflowTitle, ErrorWords::OverflowNext),
        MessageErrorKind::ContentFilter => (ErrorWords::FilterTitle, ErrorWords::FilterNext),
        MessageErrorKind::Governance => (ErrorWords::PolicyTitle, ErrorWords::NextPolicy),
        MessageErrorKind::Api => (ErrorWords::ApiTitle, ErrorWords::ApiNext),
        MessageErrorKind::Unknown => (ErrorWords::UnknownTitle, ErrorWords::UnknownNext),
    }
}

#[cfg(test)]
mod tests {
    use super::ErrorWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ErrorWords>();
    }
}
