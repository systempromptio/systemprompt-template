//! The words the project list says, in each language.

use systemprompt_ui_components::locale::{Catalogue, Locale};

systemprompt_ui_components::catalogue_keys! {
    /// A word the project list draws.
    pub(crate) enum ProjectWords {
        Heading,
        Row,
        Loading,
        Empty,
        Offline,
        Refused,
        Failed,
        Retry,
        Other,
        CmdOpen,
        CmdEarlier,
        CmdLater,
        CmdFirst,
        CmdLast,
        CmdOther,
        CmdCancel,
        Add,
    }
}

impl Catalogue for ProjectWords {
    fn text(self, locale: Locale) -> &'static str {
        match (locale, self) {
            (Locale::En, Self::Heading) => "Projects",
            (Locale::En | Locale::Fr, Self::Row) => "{{name}}, {{count}} sessions",
            (Locale::En, Self::Loading) => "Reading your projects",
            (Locale::En, Self::Empty) => "No projects yet",
            (Locale::En, Self::Offline) => "Offline: the projects show once the connection is back",
            (Locale::En, Self::Refused) => "Your role cannot see projects",
            (Locale::En, Self::Failed) => "The projects did not load: {{cause}}",
            (Locale::En, Self::Retry) => "Read the projects again",
            (Locale::En, Self::Other) => "Other sessions",
            (Locale::En, Self::CmdOpen) => "Open this project",
            (Locale::En, Self::CmdEarlier) => "Move this project up",
            (Locale::En, Self::CmdLater) => "Move this project down",
            (Locale::En, Self::CmdFirst) => "Move this project to the top",
            (Locale::En, Self::CmdLast) => "Move this project to the end",
            (Locale::En, Self::CmdOther) => "Show the sessions in no project",
            (Locale::En, Self::CmdCancel) => "Stop moving the project",
            (Locale::En, Self::Add) => "Add project",
            (Locale::Es, Self::Heading) => "Proyectos",
            (Locale::Es, Self::Row) => "{{name}}, {{count}} sesiones",
            (Locale::Es, Self::Loading) => "Leyendo tus proyectos",
            (Locale::Es, Self::Empty) => "Aún no hay proyectos",
            (Locale::Es, Self::Offline) => {
                "Sin conexión: los proyectos aparecen cuando vuelva la conexión"
            },
            (Locale::Es, Self::Refused) => "Tu rol no puede ver proyectos",
            (Locale::Es, Self::Failed) => "Los proyectos no se cargaron: {{cause}}",
            (Locale::Es, Self::Retry) => "Volver a leer los proyectos",
            (Locale::Es, Self::Other) => "Otras sesiones",
            (Locale::Es, Self::CmdOpen) => "Abrir este proyecto",
            (Locale::Es, Self::CmdEarlier) => "Subir este proyecto",
            (Locale::Es, Self::CmdLater) => "Bajar este proyecto",
            (Locale::Es, Self::CmdFirst) => "Mover este proyecto al principio",
            (Locale::Es, Self::CmdLast) => "Mover este proyecto al final",
            (Locale::Es, Self::CmdOther) => "Mostrar las sesiones sin proyecto",
            (Locale::Es, Self::CmdCancel) => "Dejar de mover el proyecto",
            (Locale::Es, Self::Add) => "Añadir proyecto",
            (Locale::Fr, Self::Heading) => "Projets",
            (Locale::Fr, Self::Loading) => "Lecture de vos projets",
            (Locale::Fr, Self::Empty) => "Aucun projet pour le moment",
            (Locale::Fr, Self::Offline) => {
                "Hors ligne : les projets apparaissent au retour de la connexion"
            },
            (Locale::Fr, Self::Refused) => "Votre rôle ne permet pas de voir les projets",
            (Locale::Fr, Self::Failed) => "Les projets ne se sont pas chargés : {{cause}}",
            (Locale::Fr, Self::Retry) => "Relire les projets",
            (Locale::Fr, Self::Other) => "Autres sessions",
            (Locale::Fr, Self::CmdOpen) => "Ouvrir ce projet",
            (Locale::Fr, Self::CmdEarlier) => "Monter ce projet",
            (Locale::Fr, Self::CmdLater) => "Descendre ce projet",
            (Locale::Fr, Self::CmdFirst) => "Placer ce projet en tête",
            (Locale::Fr, Self::CmdLast) => "Placer ce projet à la fin",
            (Locale::Fr, Self::CmdOther) => "Afficher les sessions sans projet",
            (Locale::Fr, Self::CmdCancel) => "Arrêter de déplacer le projet",
            (Locale::Fr, Self::Add) => "Ajouter un projet",
            (Locale::Nl, Self::Heading) => "Projecten",
            (Locale::Nl, Self::Row) => "{{name}}, {{count}} sessies",
            (Locale::Nl, Self::Loading) => "Je projecten worden gelezen",
            (Locale::Nl, Self::Empty) => "Nog geen projecten",
            (Locale::Nl, Self::Offline) => {
                "Offline: de projecten verschijnen zodra de verbinding terug is"
            },
            (Locale::Nl, Self::Refused) => "Je rol kan geen projecten zien",
            (Locale::Nl, Self::Failed) => "De projecten zijn niet geladen: {{cause}}",
            (Locale::Nl, Self::Retry) => "De projecten opnieuw lezen",
            (Locale::Nl, Self::Other) => "Overige sessies",
            (Locale::Nl, Self::CmdOpen) => "Dit project openen",
            (Locale::Nl, Self::CmdEarlier) => "Dit project omhoog schuiven",
            (Locale::Nl, Self::CmdLater) => "Dit project omlaag schuiven",
            (Locale::Nl, Self::CmdFirst) => "Dit project bovenaan zetten",
            (Locale::Nl, Self::CmdLast) => "Dit project onderaan zetten",
            (Locale::Nl, Self::CmdOther) => "Sessies zonder project tonen",
            (Locale::Nl, Self::CmdCancel) => "Stoppen met het project verplaatsen",
            (Locale::Nl, Self::Add) => "Project toevoegen",
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        systemprompt_ui_components::locale::parity::assert_parity::<super::ProjectWords>();
    }
}
