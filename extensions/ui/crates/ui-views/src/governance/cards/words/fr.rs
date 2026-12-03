//! What the Governance cards say in French.

use super::CardWords;

#[must_use]
pub(super) const fn text(key: CardWords) -> &'static str {
    match key {
        CardWords::Filter => "Afficher",
        CardWords::FilterAll => "Toutes les décisions",
        CardWords::FilterAllowed => "Autorisées",
        CardWords::FilterDenied => "Refusées",
        CardWords::FilterTitle => "Afficher les décisions",
        CardWords::Today => "Aujourd'hui",
        CardWords::Yesterday => "Hier",
        CardWords::Earlier => "Plus tôt",
        CardWords::Allowed => "Autorisée",
        CardWords::Warned => "Avertie",
        CardWords::Asked => "Demandée",
        CardWords::Denied => "Refusée",
        CardWords::Pending => "En attente",
        CardWords::Loading => "Chargement des décisions",
        CardWords::EmptyTitle => "Aucune décision pour l'instant.",
        CardWords::EmptyNext => {
            "Chaque appel d'outil de vos agents apparaît ici avec ce que l'instance a décidé."
        },
        CardWords::NoMatch => "Aucune décision ne correspond.",
        CardWords::Unavailable => "Gouvernance indisponible",
        CardWords::NotHere => "Indisponible ici",
        CardWords::Retry => "Réessayer",
        CardWords::Refresh => "Actualiser",
        CardWords::More => "Afficher les décisions plus anciennes",
        CardWords::StaleSince => "Affiché depuis {{when}}. {{cause}}",
        CardWords::NotDone => "Cela n'a pas abouti. {{cause}}",
        CardWords::FactOutcome => "Résultat",
        CardWords::FactTool => "Outil",
        CardWords::FactSubject => "A porté sur",
        CardWords::FactPolicy => "Politique",
        CardWords::FactReason => "Motif",
        CardWords::FactSource => "Définie par",
        CardWords::FactWhen => "Quand",
        CardWords::FactSession => "Session",
        CardWords::FactTrace => "Trace",
        CardWords::Gone => "Cette décision n'est plus listée.",
        CardWords::RowSaid => "{{outcome}} : {{call}}, {{when}}",
        CardWords::Decisions => "Décisions",
    }
}
