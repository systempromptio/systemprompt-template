//! The phone's Runs words in French.

use super::PhoneRunsWords;

#[must_use]
pub(super) const fn text(key: PhoneRunsWords) -> &'static str {
    match key {
        PhoneRunsWords::Runs => "Exécutions",
        PhoneRunsWords::Run => "Exécution",
        PhoneRunsWords::StartARun => "Lancer une exécution",
        PhoneRunsWords::ShowRuns => "Afficher les exécutions",
        PhoneRunsWords::All => "Toutes",
        PhoneRunsWords::Active => "Actives",
        PhoneRunsWords::Finished => "Terminées",
        PhoneRunsWords::RowLabel => {
            "{{title}}, {{state}}, {{mode}} par {{agent}}, mise à jour {{when}}"
        },
        PhoneRunsWords::RowWaiting => ", {{count}} en attente d'approbation",
        PhoneRunsWords::StartedTitle => "L'exécution a démarré",
        PhoneRunsWords::StartedBody => {
            "Elle s'exécute sur l'instance ; son journal défile au fur et à mesure."
        },
        PhoneRunsWords::OpenRun => "Ouvrir l'exécution",
        PhoneRunsWords::NoRuns => "Aucune exécution pour le moment.",
        PhoneRunsWords::RunsAppear => {
            "Les exécutions lancées ici, sur l'instance ou depuis le bureau apparaissent ici."
        },
        PhoneRunsWords::NoMatch => "Aucune exécution ne correspond à ce filtre.",
        PhoneRunsWords::ChooseAll => "Choisissez Toutes pour voir toutes les exécutions.",
        PhoneRunsWords::WhatRuns => "exécutions",
        PhoneRunsWords::ShowOlder => "Afficher les exécutions plus anciennes",
        PhoneRunsWords::EventLabel => "{{kind}} : {{text}} à {{when}}",
        PhoneRunsWords::Refused => "L'instance a refusé cela",
        PhoneRunsWords::HasFinished => "Cette exécution est terminée.",
        PhoneRunsWords::Steer => "Orienter l'exécution",
        PhoneRunsWords::SteerHint => "Dites à l'agent quoi faire ensuite",
        PhoneRunsWords::Send => "Envoyer",
        PhoneRunsWords::StopHeading => "Arrêter l'exécution",
        PhoneRunsWords::CancelAsk => "Annuler cette exécution ?",
        PhoneRunsWords::CancelBody => "L'agent s'arrête là où il en est.",
        PhoneRunsWords::CancelNext => {
            "Appuyez de nouveau sur Annuler l'exécution pour l'arrêter, ou sur Retour pour la laisser continuer."
        },
        PhoneRunsWords::CancelRun => "Annuler l'exécution",
        PhoneRunsWords::Cancelling => "Annulation de l'exécution",
        PhoneRunsWords::HeaderLabel => "{{mode}} par {{agent}}, {{state}}. Démarrée {{when}}.",
        PhoneRunsWords::ModeBy => "{{mode}} par {{agent}}",
        PhoneRunsWords::WhatOutputs => "résultats",
        PhoneRunsWords::NoOutputs => "Aucun résultat pour le moment.",
        PhoneRunsWords::OutputsAppear => "Ce que l'exécution renvoie apparaît ici.",
        PhoneRunsWords::Outputs => "Résultats",
        PhoneRunsWords::WhatRun => "l'exécution",
        PhoneRunsWords::NothingYet => "Rien ne s'est encore passé.",
        PhoneRunsWords::EventsAppear => {
            "Les événements apparaissent ici à mesure que l'exécution les transmet."
        },
        PhoneRunsWords::Log => "Journal",
        PhoneRunsWords::AddressFault => {
            "Retirez le nom d'utilisateur ou le mot de passe de l'adresse. Une exécution ne transporte jamais d'identifiants."
        },
        PhoneRunsWords::ModeRemote => "Mode : distant, sur l'instance",
        PhoneRunsWords::Unavailable => "Indisponible",
        PhoneRunsWords::ModeUnavailable => "Mode : distant, indisponible. {{why}}",
        PhoneRunsWords::Mode => "Mode",
        PhoneRunsWords::StartRefused => "L'instance a refusé l'exécution",
        PhoneRunsWords::StartRun => "Lancer l'exécution",
        PhoneRunsWords::Agent => "Agent",
        PhoneRunsWords::Prompt => "Consigne",
        PhoneRunsWords::PromptHint => "Que doit faire l'agent ?",
        PhoneRunsWords::Repository => "Dépôt",
        PhoneRunsWords::RepositoryHint => "Facultatif. L'exécution le récupère d'abord.",
        PhoneRunsWords::BranchOrTag => "Branche ou tag",
        PhoneRunsWords::WhatAgents => "agents",
        PhoneRunsWords::NoAgent => "Aucun agent n'est disponible.",
        PhoneRunsWords::AgentsAppear => "Les agents proposés par l'instance apparaissent ici.",
    }
}
