//! The Home page's words in French.

use super::HomeWords;

#[must_use]
pub(super) const fn text(key: HomeWords) -> &'static str {
    match key {
        HomeWords::HomePage => "Accueil",
        HomeWords::Search => "Rechercher des sessions",
        HomeWords::Projects => "Projets",
        HomeWords::Sessions => "Sessions",
        HomeWords::NoProject => "Aucun dossier choisi",
        HomeWords::AddProject => "Ouvrir un dossier",
        HomeWords::NewSession => "Nouvelle session",
        HomeWords::GoTo => "Aller à",
        HomeWords::Description => "Votre projet et les sessions que vous y avez menées.",
        HomeWords::Instance => "Instance",
        HomeWords::NoSessionsTitle => "Aucune session pour l’instant",
        HomeWords::NoSessionsLine => {
            "Démarrez une session pour demander, planifier ou construire dans ce projet. Elle apparaît ici dès qu’elle commence."
        },
    }
}
