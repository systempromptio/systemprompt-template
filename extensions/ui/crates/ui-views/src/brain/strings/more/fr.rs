//! The Brain's words for its wired reads and governing actions, in French.

use super::MoreWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: MoreWords) -> &'static str {
    match key {
        MoreWords::ReadRefused => {
            "Votre compte ne peut pas voir cette partie du Brain ; un administrateur décide qui la lit."
        },
        MoreWords::OverviewIntro => {
            "Ce que savent les agents de votre équipe et s'ils s'en servent."
        },
        MoreWords::RecalledRecently => "Rappelés, 30 jours",
        MoreWords::Disputed => "Contestés",
        MoreWords::ColFacts => "Faits actifs",
        MoreWords::NeverRecalledTitle => "{{kind}} : jamais rappelé",
        MoreWords::NeverRecalledWhy => {
            "Ces faits sont actifs, mais aucune session d'agent n'en a encore reçu. Le rappel les retient peut-être, ou aucune session ne porte sur leurs sujets."
        },
        MoreWords::NeverRecalledNext => {
            "Ouvrez ses faits et lisez Pourquoi il est rappelé sur l'un d'eux."
        },
        MoreWords::OpenItsFacts => "Ouvrir ses faits",
        MoreWords::InUse => "Utilisé",
        MoreWords::OverviewEmptyTitle => "Rien de connu pour l'instant",
        MoreWords::FactsIntro => "Trouvez un fait, voyez d'où il vient et agissez dessus.",
        MoreWords::GraphIntro => {
            "Les sujets de vos faits et les liens que les faits tracent entre eux."
        },
        MoreWords::GraphEmptyTitle => "Pas encore de liens",
        MoreWords::GraphEmpty => {
            "Les liens viennent des faits dont les champs nomment un autre sujet, comme une décision qui nomme son client. Quand de tels faits existent, ils apparaissent ici."
        },
        MoreWords::SubjectsOne => "{{count}} sujet",
        MoreWords::SubjectsOther => "{{count}} sujets",
        MoreWords::LinksOne => "{{count}} lien",
        MoreWords::LinksOther => "{{count}} liens",
        MoreWords::GraphCount => "{{subjects}}, {{links}}",
        MoreWords::GraphCountCut => "{{subjects}}, {{links}} ; les plus reliés sont affichés",
        MoreWords::Unsorted => "Sans type",
        MoreWords::GraphFind => "Trouver un sujet",
        MoreWords::GraphFindHint => "Trouver un sujet par nom ou type:id",
        MoreWords::Depth => "Jusqu'où regarder",
        MoreWords::DepthOne => "Voisins",
        MoreWords::DepthTwo => "Deux pas",
        MoreWords::Layout => "Disposition",
        MoreWords::Clustered => "Par type",
        MoreWords::Radial => "Radial",
        MoreWords::Fit => "Ajuster à la vue",
        MoreWords::GraphFilters => "Restreindre le graphe",
        MoreWords::SubjectFacts => "Faits sur ce sujet",
        MoreWords::SubjectNone => "Aucun fait visible pour vous ne porte sur ce sujet.",
        MoreWords::BackToGraph => "Retour au graphe",
        MoreWords::ActivityIntro => {
            "Ce que le Brain a donné à chaque session d'agent, et ce qu'il a retenu."
        },
        MoreWords::CorrectedWord => "L'agent l'a corrigé",
        MoreWords::CitedWord => "L'agent l'a cité",
        MoreWords::MoreRecalls => "Charger les rappels précédents",
        MoreWords::NothingHeld => "Rien n'a été retenu.",
        MoreWords::NothingGiven => "Aucun fait n'a été donné.",
        MoreWords::FactsHeld => "{{count}} faits",
        MoreWords::Resolve => "Trancher",
        MoreWords::ResolveAsk => {
            "Tranchez cette contestation. La retenir retire le fait. La rejeter confirme à nouveau le fait dès qu'aucune autre contestation n'est ouverte à son sujet."
        },
        MoreWords::ResolveNote => "Note pour l'historique (facultative)",
        MoreWords::Uphold => "Retenir : retirer le fait",
        MoreWords::Dismiss => "Rejeter : le fait demeure",
        MoreWords::Resolving => "En cours…",
        MoreWords::Cancel => "Annuler",
        MoreWords::ResolveRefused => "La contestation n'a pas été tranchée",
        MoreWords::DisputeSaid => "{{kind}} : {{reason}}",
        MoreWords::Replay => "Rejouer les 30 derniers jours",
        MoreWords::ReplayTitle => "Ce qu'ont fait les règles actuelles sur les 30 derniers jours",
        MoreWords::ReplaySaid => {
            "Événements relus avec les règles actuelles sur les 30 derniers jours : {{events}}. Ils créeraient {{create}}, réviseraient {{revise}} et contesteraient {{dispute}} faits ; {{unchanged}} restent tels quels. Rien n'a été modifié."
        },
        MoreWords::ReplayFailed => "Impossibles à rejouer : {{skipped}}.",
        MoreWords::Close => "Fermer",
        MoreWords::FieldOptional => "{{label}} (facultatif)",
        MoreWords::HintDate => "Une date, comme 2026-12-31",
        MoreWords::HintNumber => "Un nombre",
        MoreWords::HintEntity => "Un autre sujet auquel ce fait renvoie, comme type:id",
        MoreWords::HintChoice => "L'une des valeurs que ce type déclare",
        MoreWords::Yes => "Oui",
        MoreWords::No => "Non",
        MoreWords::FixedField => "{{label}} (identifie le fait, ne peut pas changer)",
        MoreWords::FormSubjectOf => "Quel {{subject}} il concerne",
        MoreWords::FormPickKind => "Choisissez d'abord le type de fait ; ses champs suivent.",
        MoreWords::EditFields => "Modifier les champs",
        MoreWords::SaveFields => "Enregistrer les champs",
        MoreWords::Saving => "Enregistrement…",
        MoreWords::Erase => "Effacer",
        MoreWords::Erasing => "Effacement…",
        MoreWords::EraseAsk => {
            "Effacer ce fait définitivement ? Il est supprimé et ne pourra plus jamais être enregistré. C'est irréversible."
        },
        MoreWords::EraseYes => "Effacer définitivement",
        MoreWords::EditRefused => "Les champs n'ont pas été enregistrés",
        MoreWords::CmdMoreRecalls => "Brain : charger les rappels précédents",
        MoreWords::CmdTopic => "Brain : filtrer les faits par ce sujet",
        MoreWords::CmdGraphKind => "Graphe du Brain : n'afficher que ce type",
        MoreWords::CmdGraphTopic => "Graphe du Brain : n'afficher que ce sujet",
        MoreWords::CmdDepthOne => "Graphe du Brain : voisins seulement",
        MoreWords::CmdDepthTwo => "Graphe du Brain : deux pas",
        MoreWords::CmdClustered => "Graphe du Brain : disposer par type",
        MoreWords::CmdRadial => "Graphe du Brain : disposition radiale",
        MoreWords::CmdGraphFind => "Graphe du Brain : trouver un sujet",
        MoreWords::CmdGraphFit => "Graphe du Brain : ajuster à la vue",
        MoreWords::CmdGraphPickClose => "Graphe du Brain : fermer le sélecteur",
        MoreWords::CmdCloseSubject => "Graphe du Brain : fermer le sujet",
        MoreWords::CmdAskResolve => "Brain : trancher cette contestation",
        MoreWords::CmdUphold => "Brain : retenir la contestation et retirer le fait",
        MoreWords::CmdDismiss => "Brain : rejeter la contestation, le fait demeure",
        MoreWords::CmdCancelResolve => "Brain : arrêter de trancher",
        MoreWords::CmdReplay => "Brain : rejouer les 30 derniers jours avec les règles actuelles",
        MoreWords::CmdCloseReplay => "Brain : fermer la relecture",
        MoreWords::CmdAskErase => "Brain : effacer ce fait",
        MoreWords::CmdErase => "Brain : effacer ce fait définitivement",
        MoreWords::CmdEditFields => "Brain : modifier les champs de ce fait",
        MoreWords::CmdSaveFields => "Brain : enregistrer les champs",
        MoreWords::CmdCancelEdit => "Brain : arrêter de modifier les champs",
        MoreWords::CmdFormFlag => "Brain : basculer ce champ du nouveau fait",
        MoreWords::CmdEditFlag => "Brain : basculer ce champ du fait",
        MoreWords::Today => "Aujourd'hui",
        MoreWords::Yesterday => "Hier",
        MoreWords::AllStatuses => "Tous",
        MoreWords::FactsHeldOne => "{{count}} fait",
        MoreWords::SessionLine => "Session {{session}}",
        MoreWords::OpenKindFacts => "Ouvrir les faits d'un type",
        MoreWords::KindRates => "Cité {{cited}}, corrigé {{corrected}}",
        MoreWords::TabTaxonomy => "Taxonomie",
        MoreWords::CmdTabTaxonomy => "Brain : afficher la taxonomie",
        MoreWords::TaxonomyIntro => {
            "Comment le Brain est organisé : les types de faits qu’il contient, leurs sujets et les liens entre types."
        },
        MoreWords::TaxonomyKinds => "Types",
        MoreWords::ColWhat => "Ce qu’il contient",
        MoreWords::NeverWord => "Jamais",
        MoreWords::TaxonomyTopics => "Sujets",
        MoreWords::TopicsEmpty => "Aucun sujet n’est déclaré.",
        MoreWords::TaxonomyLinks => "Liens entre types",
        MoreWords::LinksEmpty => "Aucun fait ne relie encore un type à un autre.",
        MoreWords::KindLink => "{{from}} → {{to}}",
        MoreWords::LinkVia => "Via {{field}}",
        MoreWords::TaxonomyGaps => {
            "Les synonymes, les poids d’importance et les audiences des sujets ne sont pas encore affichés ici."
        },
        MoreWords::KindPick => "Type",
        MoreWords::TopicPick => "Sujet",
        MoreWords::AllKinds => "Tous les types",
        MoreWords::AllTopics => "Tous les sujets",
        MoreWords::PickedKind => "Type : {{name}}",
        MoreWords::PickedTopic => "Sujet : {{name}}",
        MoreWords::ActiveFilters => "Affichage limité à",
        MoreWords::Summary => "Résumé",
        MoreWords::SubjectWord => "Sujet traité",
        MoreWords::History => "Historique",
        MoreWords::EnteredBy => "Saisi par {{name}}",
        MoreWords::EnteredByTeam => "Saisi par un membre de l’équipe",
        MoreWords::ByTeammate => "Un membre de l’équipe",
        MoreWords::ByBrain => "Le Brain",
        MoreWords::MoreActions => "Autres actions",
        MoreWords::FieldDays => "{{count}} jours",
        MoreWords::GoneFact => "Un fait supprimé depuis ou hors de ce que vous pouvez lire",
        MoreWords::GoneTitle => "Ce fait n’est pas disponible",
        MoreWords::GoneCause => {
            "Il a peut-être été effacé ou remplacé depuis, ou il appartient à un projet ou un groupe que votre compte ne lit pas. Être administrateur n’élargit pas ce que le Brain vous montre."
        },
        MoreWords::RecallGroupOne => "{{count}} rappel dans cette session",
        MoreWords::RecallGroupOther => "{{count}} rappels dans cette session",
        MoreWords::KindsByFacts => "Types par faits actifs",
        MoreWords::NeverRecalledHead => "Jamais rappelé",
    }
}
