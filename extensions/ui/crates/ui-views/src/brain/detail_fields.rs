//! A fact's fields as a reader names them: words in sentence case with the
//! usual acronyms in capitals, a count of days, a rate as a percentage and a
//! position to one decimal.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::{MoreWords as M, percent};

const ACRONYMS: [&str; 11] = [
    "ctr", "cpc", "url", "id", "seo", "aeo", "ai", "api", "crm", "gsc", "kpi",
];

pub(super) const SUMMARY_FIELDS: [&str; 3] = ["Kind", "Subject", "Status"];

fn decimal(locale: Locale, value: f64) -> String {
    let shown = format!("{value:.1}");
    let shown = shown.strip_suffix(".0").unwrap_or(&shown).to_owned();
    match locale {
        Locale::En => shown,
        Locale::Es | Locale::Fr | Locale::Nl => shown.replace('.', ","),
    }
}

fn percent_of(locale: Locale, value: f64) -> String {
    let shown = decimal(locale, value);
    match locale {
        Locale::En | Locale::Nl => format!("{shown}%"),
        Locale::Es | Locale::Fr => format!("{shown}\u{a0}%"),
    }
}

fn spoken(words: &[String]) -> String {
    words
        .iter()
        .enumerate()
        .map(|(i, word)| {
            if ACRONYMS.contains(&word.as_str()) {
                return word.to_uppercase();
            }
            if i > 0 {
                return word.clone();
            }
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub(super) fn humane(locale: Locale, label: &str, value: &str) -> (String, String) {
    let mut words: Vec<String> = label
        .split([' ', '_'])
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let number = value.trim().parse::<f64>().ok();
    let last = words.last().cloned().unwrap_or_default();
    let shown = match number {
        Some(_) if last == "days" && words.len() > 1 => {
            words.pop();
            M::FieldDays.say(locale, &[("count", value.trim())])
        },
        Some(n) if words.iter().any(|w| w == "ctr") => percent_of(locale, n),
        Some(n) if last == "rate" && (0.0..=1.0).contains(&n) => percent(locale, n),
        Some(n) if words.iter().any(|w| w == "position") => decimal(locale, n),
        _ => value.to_owned(),
    };
    (spoken(&words), shown)
}

#[cfg(test)]
mod tests {
    use super::humane;
    use systemprompt_ui_components::locale::Locale;

    fn said(label: &str, value: &str) -> (String, String) {
        humane(Locale::En, label, value)
    }

    #[test]
    fn fields_read_as_a_person_would_name_them() {
        assert_eq!(said("Ctr", "2.34"), ("CTR".to_owned(), "2.3%".to_owned()));
        assert_eq!(
            said("Window days", "28"),
            ("Window".to_owned(), "28 days".to_owned())
        );
        assert_eq!(
            said("Position", "7.26"),
            ("Position".to_owned(), "7.3".to_owned())
        );
        assert_eq!(
            said("Cited rate", "0.42"),
            ("Cited rate".to_owned(), "42%".to_owned())
        );
        assert_eq!(
            said("Primary keyword", "ai gateway"),
            ("Primary keyword".to_owned(), "ai gateway".to_owned())
        );
        assert_eq!(
            said("Page url", "/guides/x"),
            ("Page URL".to_owned(), "/guides/x".to_owned())
        );
    }

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(humane(Locale::Fr, "Ctr", "2.5").1, "2,5\u{a0}%".to_owned());
        assert_eq!(humane(Locale::Nl, "Position", "3").1, "3".to_owned());
    }
}
