//! One and other: the two plural forms every key that counts carries, and
//! the rule each language picks between them by.

use super::Locale;
use super::catalogue::{Arg, Catalogue};
use super::fill::fill;

/// Which of a counted key's two forms a number takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    One,
    Other,
}

impl Form {
    #[must_use]
    pub const fn of(locale: Locale, count: u64) -> Self {
        let one = match locale {
            Locale::Fr => count < 2,
            Locale::En | Locale::Es | Locale::Nl => count == 1,
        };
        if one { Self::One } else { Self::Other }
    }
}

/// A counted string: its one and other keys, both filled with `{{count}}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plural<K> {
    pub one: K,
    pub other: K,
}

impl<K: Catalogue> Plural<K> {
    #[must_use]
    pub const fn new(one: K, other: K) -> Self {
        Self { one, other }
    }

    #[must_use]
    pub const fn key(self, locale: Locale, count: u64) -> K {
        match Form::of(locale, count) {
            Form::One => self.one,
            Form::Other => self.other,
        }
    }

    #[must_use]
    pub fn say(self, locale: Locale, count: u64, args: &[Arg<'_>]) -> String {
        let number = count.to_string();
        let mut all: Vec<Arg<'_>> = vec![("count", number.as_str())];
        all.extend_from_slice(args);
        fill(self.key(locale, count).text(locale), &all)
    }
}
