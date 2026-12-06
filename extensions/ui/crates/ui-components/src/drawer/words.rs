//! The view shell's own words: its sub-navigation's name, the details
//! button and the details panel's name, one table per language.

use crate::locale::{Catalogue, Locale};

crate::catalogue_keys! {
    pub enum ShellWords {
        Sections,
        ShowDetails,
        Details,
    }
}

impl Catalogue for ShellWords {
    fn text(self, locale: Locale) -> &'static str {
        match (locale, self) {
            (Locale::En | Locale::Fr, Self::Sections) => "Sections",
            (Locale::En, Self::ShowDetails) => "Show details",
            (Locale::En | Locale::Nl, Self::Details) => "Details",
            (Locale::Es, Self::Sections) => "Secciones",
            (Locale::Es, Self::ShowDetails) => "Mostrar detalles",
            (Locale::Es, Self::Details) => "Detalles",
            (Locale::Fr, Self::ShowDetails) => "Afficher les détails",
            (Locale::Fr, Self::Details) => "Détails",
            (Locale::Nl, Self::Sections) => "Onderdelen",
            (Locale::Nl, Self::ShowDetails) => "Details tonen",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ShellWords;
    use crate::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ShellWords>();
    }
}
