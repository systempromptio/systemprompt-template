//! The typed catalogue: a view's keys as an enum whose every member each
//! language's table must answer, so a missing translation is a compile error
//! and a placeholder drift is a test failure.

use std::fmt::Debug;

use super::Locale;
use super::fill::fill;

/// A named argument for a `{{name}}` placeholder.
pub type Arg<'a> = (&'static str, &'a str);

/// Every key of a catalogue, listed so the parity checks can walk them.
/// `catalogue_keys!` writes it from the enum, so the list cannot fall behind.
pub trait Keys: Copy + Eq + Debug + 'static {
    const ALL: &'static [Self];
}

/// A view's strings: each key's text in each language.
pub trait Catalogue: Keys {
    fn text(self, locale: Locale) -> &'static str;

    fn say(self, locale: Locale, args: &[Arg<'_>]) -> String {
        fill(self.text(locale), args)
    }
}

#[macro_export]
macro_rules! catalogue_keys {
    ($(#[$meta:meta])* $vis:vis enum $name:ident { $($(#[$kmeta:meta])* $key:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $name {
            $($(#[$kmeta])* $key),+
        }

        impl $crate::locale::Keys for $name {
            const ALL: &'static [Self] = &[$(Self::$key),+];
        }
    };
}
