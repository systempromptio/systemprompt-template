//! The checks every strings module runs in its tests.
//!
//! Each language has the
//! English placeholders and no others, no text is empty or carries a
//! single-brace placeholder, and no sentence was left in English.

use super::fill::{placeholders, single_brace, without_placeholders};
use super::{Catalogue, Locale};

// Why: names and short tokens read the same in every language; three or
// more matching words of three letters were left untranslated.
const UNTRANSLATED_WORDS: usize = 3;
const WORD_LETTERS: usize = 3;

/// One thing wrong with a catalogue, named by key and language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    Empty {
        key: String,
        locale: Locale,
    },
    SingleBrace {
        key: String,
        locale: Locale,
    },
    Placeholders {
        key: String,
        locale: Locale,
        english: Vec<String>,
        found: Vec<String>,
    },
    Untranslated {
        key: String,
        locale: Locale,
    },
}

fn words(text: &str) -> usize {
    without_placeholders(text)
        .split(|c: char| !c.is_ascii_alphabetic())
        .filter(|word| word.len() >= WORD_LETTERS)
        .count()
}

fn owned(names: Vec<&str>) -> Vec<String> {
    names.into_iter().map(str::to_owned).collect()
}

#[must_use]
pub fn findings<K: Catalogue>() -> Vec<Finding> {
    let mut out = Vec::new();
    for &key in K::ALL {
        let name = format!("{key:?}");
        let english = key.text(Locale::En);
        for locale in Locale::ALL {
            let text = key.text(locale);
            if text.trim().is_empty() {
                out.push(Finding::Empty {
                    key: name.clone(),
                    locale,
                });
            }
            if single_brace(text) {
                out.push(Finding::SingleBrace {
                    key: name.clone(),
                    locale,
                });
            }
            if locale == Locale::En {
                continue;
            }
            let (want, got) = (placeholders(english), placeholders(text));
            if want != got {
                out.push(Finding::Placeholders {
                    key: name.clone(),
                    locale,
                    english: owned(want),
                    found: owned(got),
                });
            }
            if text == english && words(english) >= UNTRANSLATED_WORDS {
                out.push(Finding::Untranslated {
                    key: name.clone(),
                    locale,
                });
            }
        }
    }
    out
}

pub fn assert_parity<K: Catalogue>() {
    let found = findings::<K>();
    assert!(
        found.is_empty(),
        "the catalogue's languages disagree: {found:#?}"
    );
}
