//! The app's language.
//!
//! Which of the four it speaks, the typed catalogue a
//! view's strings module writes one table per language in, plural forms, and
//! relative times and dates said in that language. A view's strings module
//! declares its keys with `catalogue_keys!`, writes `en.rs`, `es.rs`, `fr.rs`
//! and `nl.rs` as one exhaustive `match` each, implements `Catalogue` by
//! picking the table, and calls `parity::assert_parity` in its tests.

mod catalogue;
mod fill;
pub mod parity;
mod plural;
mod relative;
pub mod strings;

#[cfg(test)]
mod tests;

pub use catalogue::{Arg, Catalogue, Keys};
pub use fill::{fill, placeholders, single_brace};
pub use plural::{Form, Plural};
pub use relative::{Elapsed, Month, ago, ago_short, date};

/// A language the app is written in. English is the source every other
/// table is checked against.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Locale {
    #[default]
    En,
    Es,
    Fr,
    Nl,
}

impl Locale {
    pub const ALL: [Self; 4] = [Self::En, Self::Es, Self::Fr, Self::Nl];

    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
            Self::Fr => "fr",
            Self::Nl => "nl",
        }
    }

    #[must_use]
    pub const fn endonym(self) -> &'static str {
        strings::endonym(self)
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        let primary = value
            .trim()
            .split(['-', '_', '.', '@'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        Self::ALL.into_iter().find(|locale| locale.tag() == primary)
    }

    #[must_use]
    pub fn choose(preference: Option<&str>, system: Option<&str>) -> Self {
        preference
            .and_then(Self::parse)
            .or_else(|| system.and_then(Self::parse))
            .unwrap_or_default()
    }
}
