//! Figures as each language writes them: grouped thousands and percentages.

use systemprompt_ui_components::locale::Locale;

const GROUP: usize = 3;

const fn separator(locale: Locale) -> char {
    match locale {
        Locale::En => ',',
        Locale::Es | Locale::Nl => '.',
        Locale::Fr => '\u{202f}',
    }
}

#[must_use]
pub(crate) fn number(locale: Locale, n: u64) -> String {
    group(locale, &n.to_string())
}

fn group(locale: Locale, digits: &str) -> String {
    let lead = digits.len() % GROUP;
    let mut out = String::with_capacity(digits.len() + digits.len() / GROUP);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (i + GROUP - lead).is_multiple_of(GROUP) {
            out.push(separator(locale));
        }
        out.push(c);
    }
    out
}

#[must_use]
pub(crate) fn count(locale: Locale, n: usize) -> String {
    number(locale, u64::try_from(n).unwrap_or(u64::MAX))
}

#[must_use]
pub(crate) fn percent(locale: Locale, rate: f64) -> String {
    let whole = (rate.clamp(0.0, 1.0) * 100.0).round();
    let shown = group(locale, &format!("{whole:.0}"));
    match locale {
        Locale::En | Locale::Nl => format!("{shown}%"),
        Locale::Es | Locale::Fr => format!("{shown}\u{a0}%"),
    }
}

#[cfg(test)]
mod tests {
    use super::{number, percent};
    use systemprompt_ui_components::locale::Locale;

    #[test]
    fn figures_follow_the_language() {
        assert_eq!(number(Locale::En, 1_234_567), "1,234,567");
        assert_eq!(number(Locale::Nl, 1_234), "1.234");
        assert_eq!(number(Locale::Fr, 12_345), "12\u{202f}345");
        assert_eq!(number(Locale::Es, 999), "999");
        assert_eq!(percent(Locale::En, 0.425), "43%");
        assert_eq!(percent(Locale::Fr, 0.5), "50\u{a0}%");
    }
}
