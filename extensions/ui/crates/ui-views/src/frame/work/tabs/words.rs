//! The words of the document tab strip, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum TabWords {
        Strip,
        Close,
        More,
        CmdNext,
        CmdPrevious,
        CmdClose,
        CmdSelect,
        CmdEarlier,
        CmdLater,
        CmdOverflow,
    }
}

impl Catalogue for TabWords {
    fn text(self, locale: Locale) -> &'static str {
        match (locale, self) {
            (Locale::En, Self::Strip) => "Open documents",
            (Locale::En, Self::Close) => "Close {{name}}",
            (Locale::En, Self::More) => "{{count}} more documents",
            (Locale::En, Self::CmdNext) => "Show the next document",
            (Locale::En, Self::CmdPrevious) => "Show the previous document",
            (Locale::En, Self::CmdClose) => "Close this document's tab",
            (Locale::En, Self::CmdSelect) => "Show this document",
            (Locale::En, Self::CmdEarlier) => "Move this tab earlier",
            (Locale::En, Self::CmdLater) => "Move this tab later",
            (Locale::En, Self::CmdOverflow) => "List every open document",
            (Locale::Es, Self::Strip) => "Documentos abiertos",
            (Locale::Es, Self::Close) => "Cerrar {{name}}",
            (Locale::Es, Self::More) => "{{count}} documentos más",
            (Locale::Es, Self::CmdNext) => "Mostrar el documento siguiente",
            (Locale::Es, Self::CmdPrevious) => "Mostrar el documento anterior",
            (Locale::Es, Self::CmdClose) => "Cerrar la pestaña de este documento",
            (Locale::Es, Self::CmdSelect) => "Mostrar este documento",
            (Locale::Es, Self::CmdEarlier) => "Mover esta pestaña antes",
            (Locale::Es, Self::CmdLater) => "Mover esta pestaña después",
            (Locale::Es, Self::CmdOverflow) => "Listar todos los documentos abiertos",
            (Locale::Fr, Self::Strip) => "Documents ouverts",
            (Locale::Fr, Self::Close) => "Fermer {{name}}",
            (Locale::Fr, Self::More) => "{{count}} autres documents",
            (Locale::Fr, Self::CmdNext) => "Afficher le document suivant",
            (Locale::Fr, Self::CmdPrevious) => "Afficher le document précédent",
            (Locale::Fr, Self::CmdClose) => "Fermer l'onglet de ce document",
            (Locale::Fr, Self::CmdSelect) => "Afficher ce document",
            (Locale::Fr, Self::CmdEarlier) => "Déplacer cet onglet plus tôt",
            (Locale::Fr, Self::CmdLater) => "Déplacer cet onglet plus loin",
            (Locale::Fr, Self::CmdOverflow) => "Lister tous les documents ouverts",
            (Locale::Nl, Self::Strip) => "Open documenten",
            (Locale::Nl, Self::Close) => "{{name}} sluiten",
            (Locale::Nl, Self::More) => "Nog {{count}} documenten",
            (Locale::Nl, Self::CmdNext) => "Het volgende document tonen",
            (Locale::Nl, Self::CmdPrevious) => "Het vorige document tonen",
            (Locale::Nl, Self::CmdClose) => "Het tabblad van dit document sluiten",
            (Locale::Nl, Self::CmdSelect) => "Dit document tonen",
            (Locale::Nl, Self::CmdEarlier) => "Dit tabblad naar voren schuiven",
            (Locale::Nl, Self::CmdLater) => "Dit tabblad naar achteren schuiven",
            (Locale::Nl, Self::CmdOverflow) => "Alle open documenten tonen",
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        systemprompt_ui_components::locale::parity::assert_parity::<super::TabWords>();
    }
}
