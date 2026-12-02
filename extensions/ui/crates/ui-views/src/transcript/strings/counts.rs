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

const fn decimal(locale: Locale) -> char {
    match locale {
        Locale::En => '.',
        Locale::Es | Locale::Fr | Locale::Nl => ',',
    }
}

#[must_use]
pub(crate) fn grouped(locale: Locale, n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(group(locale));
        }
        out.push(c);
    }
    out
}

// Why: a caption figure stays short: exact under a thousand, then one
// decimal of thousands or millions; `k` and `M` are symbols in every
// language, only the decimal mark moves.
#[must_use]
pub(crate) fn figure(locale: Locale, n: u64) -> String {
    let (unit, symbol) = match n {
        0..THOUSAND => return grouped(locale, n),
        THOUSAND..MILLION => (THOUSAND, 'k'),
        _ => (MILLION, 'M'),
    };
    let tenths = n.saturating_mul(10).saturating_add(unit / 2) / unit;
    let whole = grouped(locale, tenths / 10);
    format!("{whole}{}{}{symbol}", decimal(locale), tenths % 10)
}

#[must_use]
pub fn tokens(locale: Locale, n: u64) -> String {
    let key = Plural::new(W::TokenOne, W::TokenOther).key(locale, n);
    key.say(locale, &[("count", &grouped(locale, n))])
}

const THOUSAND: u64 = 1_000;
const MILLION: u64 = 1_000_000;

#[cfg(test)]
mod tests {
    use super::{figure, grouped};
    use systemprompt_ui_components::locale::Locale;

    #[test]
    fn a_figure_is_exact_under_a_thousand_and_one_decimal_above() {
        assert_eq!(figure(Locale::En, 14), "14");
        assert_eq!(figure(Locale::En, 999), "999");
        assert_eq!(figure(Locale::En, 1_000), "1.0k");
        assert_eq!(figure(Locale::En, 21_034), "21.0k");
        assert_eq!(figure(Locale::En, 21_050), "21.1k");
        assert_eq!(figure(Locale::Fr, 21_034), "21,0k");
        assert_eq!(figure(Locale::En, 1_250_000), "1.3M");
    }

    #[test]
    fn a_long_figure_is_grouped_in_each_language() {
        assert_eq!(grouped(Locale::En, 21_034), "21,034");
        assert_eq!(grouped(Locale::Nl, 21_034), "21.034");
        assert_eq!(grouped(Locale::Fr, 21_034), "21\u{202f}034");
    }
}
