//! The transcript's counts in words: a reply's tokens, exact and short.

use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};

use super::TranscriptWords as W;

// Why: the digit group mark each language writes in a long figure.
const fn group(locale: Locale) -> char {
    match locale {
        Locale::En => ',',
        Locale::Es | Locale::Nl => '.',
        Locale::Fr => '\u{202f}',
    }
}

#[must_use]
pub(crate) fn thousands_of_tokens(locale: Locale, n: u64) -> String {
    W::Thousands.say(locale, &[("count", &(n / 1_000).to_string())])
}

#[must_use]
pub fn tokens(locale: Locale, n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(group(locale));
        }
        out.push(c);
    }
    let key = Plural::new(W::TokenOne, W::TokenOther).key(locale, n);
    key.say(locale, &[("count", &out)])
}
