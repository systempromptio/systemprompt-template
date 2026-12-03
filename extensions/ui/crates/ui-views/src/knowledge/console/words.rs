//! Every word the knowledge console shows, one table per language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

systemprompt_ui_components::catalogue_keys! {
    /// A word or sentence the knowledge console draws.
    pub(crate) enum ConsoleWords {
        Title,
        Figures,
        Spaces,
        Documents,
        Variants,
        Chunks,
        Files,
        Pending,
        Failed,
        Figure,
        Loading,
        NoSpaces,
        SpaceLine,
        NewSpace,
        NewSpaceHint,
        Create,
        Creating,
        Refresh,
        Close,
        CmdClose,
        CmdCreate,
        CmdRefresh,
    }
}

impl Catalogue for ConsoleWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en(self),
            Locale::Es => es(self),
            Locale::Fr => fr(self),
            Locale::Nl => nl(self),
        }
    }
}

const fn en(key: ConsoleWords) -> &'static str {
    match key {
        ConsoleWords::Title => "Knowledge console",
        ConsoleWords::Figures => "The index",
        ConsoleWords::Spaces => "Spaces",
        ConsoleWords::Documents => "Documents",
        ConsoleWords::Variants => "Language versions",
        ConsoleWords::Chunks => "Indexed passages",
        ConsoleWords::Files => "Files",
        ConsoleWords::Pending => "Waiting to be indexed",
        ConsoleWords::Failed => "Failed to index",
        ConsoleWords::Figure => "{{label}}: {{value}}",
        ConsoleWords::Loading => "Reading the figures...",
        ConsoleWords::NoSpaces => "There are no spaces yet.",
        ConsoleWords::SpaceLine => "{{name}} ({{slug}}), {{count}} documents",
        ConsoleWords::NewSpace => "New space",
        ConsoleWords::NewSpaceHint => "Name of the space",
        ConsoleWords::Create => "Create space",
        ConsoleWords::Creating => "Creating...",
        ConsoleWords::Refresh => "Refresh",
        ConsoleWords::Close => "Close",
        ConsoleWords::CmdClose => "Close the knowledge console",
        ConsoleWords::CmdCreate => "Create the space named",
        ConsoleWords::CmdRefresh => "Read the knowledge console again",
    }
}

const fn es(key: ConsoleWords) -> &'static str {
    match key {
        ConsoleWords::Title => "Consola de conocimiento",
        ConsoleWords::Figures => "El índice",
        ConsoleWords::Spaces => "Espacios",
        ConsoleWords::Documents => "Documentos",
        ConsoleWords::Variants => "Versiones por idioma",
        ConsoleWords::Chunks => "Pasajes indexados",
        ConsoleWords::Files => "Archivos",
        ConsoleWords::Pending => "Pendientes de indexar",
        ConsoleWords::Failed => "Fallos al indexar",
        ConsoleWords::Figure => "{{label}}: {{value}}",
        ConsoleWords::Loading => "Leyendo las cifras...",
        ConsoleWords::NoSpaces => "Aún no hay espacios.",
        ConsoleWords::SpaceLine => "{{name}} ({{slug}}), {{count}} documentos",
        ConsoleWords::NewSpace => "Nuevo espacio",
        ConsoleWords::NewSpaceHint => "Nombre del espacio",
        ConsoleWords::Create => "Crear espacio",
        ConsoleWords::Creating => "Creando...",
        ConsoleWords::Refresh => "Actualizar",
        ConsoleWords::Close => "Cerrar",
        ConsoleWords::CmdClose => "Cerrar la consola de conocimiento",
        ConsoleWords::CmdCreate => "Crear el espacio indicado",
        ConsoleWords::CmdRefresh => "Volver a leer la consola de conocimiento",
    }
}

const fn fr(key: ConsoleWords) -> &'static str {
    match key {
        ConsoleWords::Title => "Console des connaissances",
        ConsoleWords::Figures => "L'index",
        ConsoleWords::Spaces => "Espaces",
        ConsoleWords::Documents => "Documents",
        ConsoleWords::Variants => "Versions linguistiques",
        ConsoleWords::Chunks => "Passages indexés",
        ConsoleWords::Files => "Fichiers",
        ConsoleWords::Pending => "En attente d'indexation",
        ConsoleWords::Failed => "Échecs d'indexation",
        ConsoleWords::Figure => "{{label}} : {{value}}",
        ConsoleWords::Loading => "Lecture des chiffres...",
        ConsoleWords::NoSpaces => "Il n'y a encore aucun espace.",
        ConsoleWords::SpaceLine => "{{name}} ({{slug}}), {{count}} documents",
        ConsoleWords::NewSpace => "Nouvel espace",
        ConsoleWords::NewSpaceHint => "Nom de l'espace",
        ConsoleWords::Create => "Créer l'espace",
        ConsoleWords::Creating => "Création...",
        ConsoleWords::Refresh => "Actualiser",
        ConsoleWords::Close => "Fermer",
        ConsoleWords::CmdClose => "Fermer la console des connaissances",
        ConsoleWords::CmdCreate => "Créer l'espace nommé",
        ConsoleWords::CmdRefresh => "Relire la console des connaissances",
    }
}

const fn nl(key: ConsoleWords) -> &'static str {
    match key {
        ConsoleWords::Title => "Kennisconsole",
        ConsoleWords::Figures => "De index",
        ConsoleWords::Spaces => "Ruimtes",
        ConsoleWords::Documents => "Documenten",
        ConsoleWords::Variants => "Taalversies",
        ConsoleWords::Chunks => "Geïndexeerde passages",
        ConsoleWords::Files => "Bestanden",
        ConsoleWords::Pending => "Wacht op indexering",
        ConsoleWords::Failed => "Indexering mislukt",
        ConsoleWords::Figure => "{{label}}: {{value}}",
        ConsoleWords::Loading => "Cijfers worden gelezen...",
        ConsoleWords::NoSpaces => "Er zijn nog geen ruimtes.",
        ConsoleWords::SpaceLine => "{{name}} ({{slug}}), {{count}} documenten",
        ConsoleWords::NewSpace => "Nieuwe ruimte",
        ConsoleWords::NewSpaceHint => "Naam van de ruimte",
        ConsoleWords::Create => "Ruimte maken",
        ConsoleWords::Creating => "Bezig met maken...",
        ConsoleWords::Refresh => "Vernieuwen",
        ConsoleWords::Close => "Sluiten",
        ConsoleWords::CmdClose => "Sluit de kennisconsole",
        ConsoleWords::CmdCreate => "Maak de genoemde ruimte",
        ConsoleWords::CmdRefresh => "Lees de kennisconsole opnieuw",
    }
}

#[cfg(test)]
mod tests {
    use super::ConsoleWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<ConsoleWords>();
    }
}
