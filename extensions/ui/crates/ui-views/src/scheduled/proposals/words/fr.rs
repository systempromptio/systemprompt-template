//! A routine proposal card's words in French.

use super::ProposalWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: ProposalWords) -> &'static str {
    match key {
        ProposalWords::CreateTitle => "L'agent veut créer une tâche",
        ProposalWords::CreateNote => "Rien n'est créé tant que vous n'appuyez pas sur Planifier.",
        ProposalWords::UpdateTitle => "L'agent veut modifier une tâche",
        ProposalWords::UpdateNote => "Rien ne change tant que vous n'appuyez pas sur Enregistrer.",
        ProposalWords::DeleteTitle => "L'agent veut supprimer une tâche",
        ProposalWords::DeleteNote => {
            "Sa planification s’arrête. Les exécutions passées restent où elles sont."
        },
        ProposalWords::RunTitle => "Exécuter maintenant ?",
        ProposalWords::RunNote => {
            "Cette tâche est réglée sur Ne pas demander : elle peut modifier des fichiers et lancer des commandes sans vous demander. Rien ne s'exécute tant que vous n'appuyez pas sur Exécuter maintenant."
        },
        ProposalWords::SettingsTitle => "L'agent veut modifier un réglage",
        ProposalWords::Schedule => "Planifier",
        ProposalWords::Save => "Enregistrer",
        ProposalWords::Delete => "Supprimer",
        ProposalWords::RunNow => "Exécuter maintenant",
        ProposalWords::Edit => "Modifier d’abord",
        ProposalWords::DoneEditing => "Arrêter de modifier",
        ProposalWords::RejectReason => "Refuser avec un motif",
        ProposalWords::Reject => "Refuser",
        ProposalWords::Cancel => "Annuler",
        ProposalWords::Reason => "Pourquoi pas",
        ProposalWords::ReasonHint => "Dites à l'agent quoi changer",
        ProposalWords::Name => "Nom",
        ProposalWords::Instructions => "Instructions",
        ProposalWords::NewInstructions => "Nouvelles instructions",
        ProposalWords::Changes => "Ce qui change",
        ProposalWords::Fields => "La tâche",
        ProposalWords::ChangeLine => "{{field}} : de {{before}} à {{after}}",
        ProposalWords::FieldLine => "{{field}} : {{value}}",
        ProposalWords::None => "Aucun",
        ProposalWords::On => "Activé",
        ProposalWords::Off => "Désactivé",
        ProposalWords::FieldRoutine => "Tâche",
        ProposalWords::FieldSchedule => "Planification",
        ProposalWords::FieldPlace => "S'exécute sur",
        ProposalWords::FieldPermissions => "Autorisations",
        ProposalWords::FieldFolder => "Dossier du projet",
        ProposalWords::FieldConnectors => "Connecteurs",
        ProposalWords::FieldNotify => "Notifications",
        ProposalWords::FieldRuns => "Exécute",
        ProposalWords::FieldCheck => "Seulement si",
        ProposalWords::FieldRetry => "En cas d'échec",
        ProposalWords::FieldBackground => "Continuer les tâches avec l'application fermée",
        ProposalWords::FieldOrigin => "Origine",
        ProposalWords::WarnBypass => {
            "La tâche peut modifier des fichiers et lancer des commandes sans vous demander."
        },
        ProposalWords::WarnCommand => {
            "Chaque exécution lance cette commande sur votre ordinateur en votre nom, sans demander."
        },
        ProposalWords::WarnAsks => {
            "Chaque exécution attend votre réponse quand elle a besoin d'une autorisation pour un outil."
        },
        ProposalWords::Missing => {
            "Pas encore dans vos identifiants : {{names}}. Créez-les d'abord ; l'agent ne demande jamais leurs valeurs dans le chat."
        },
        ProposalWords::Credentials => "Identifiants",
        ProposalWords::ShowInput => "Afficher l'entrée complète",
        ProposalWords::HideInput => "Masquer l'entrée complète",
        ProposalWords::Failed => "Non effectué : {{cause}}",
        ProposalWords::Accepted => "Acceptée",
        ProposalWords::Rejected => "Refusée",
        ProposalWords::RejectedWhy => "Refusée : {{reason}}",
        ProposalWords::CmdAccept => "Accepter la proposition",
        ProposalWords::CmdEdit => "Modifier la proposition d’abord",
        ProposalWords::CmdCancelEdit => "Arrêter de modifier la proposition",
        ProposalWords::CmdOpenReject => "Refuser la proposition avec un motif",
        ProposalWords::CmdCancelReject => "Garder la proposition",
        ProposalWords::CmdReject => "Refuser la proposition",
        ProposalWords::CmdToggleInput => "Afficher ou masquer l'entrée complète",
        ProposalWords::CmdCredentials => "Ouvrir les identifiants",
        ProposalWords::CreateWithChat => "Créer avec un chat",
        ProposalWords::CmdCreateWithChat => "Créer une tâche planifiée dans un chat",
        ProposalWords::SetupPrompt => {
            "Aide-moi à configurer une tâche planifiée. Demande-moi ce qu'elle doit faire, à quelle fréquence et à quel moment elle doit s'exécuter, puis crée-la."
        },
        ProposalWords::FieldEvent => "Suit",
        ProposalWords::FieldCommand => "Commande",
        ProposalWords::WithheldLine => {
            "{{field}} : {{value}}. Cet ordinateur ne l'exécute pas encore."
        },
        ProposalWords::CloudWaiting => {
            "En attente de l'accès à Cloud. Vous pourrez répondre à cette carte dès que Cloud sera prêt."
        },
        ProposalWords::CloudUnavailable => {
            "Cloud n'est pas disponible pour ce compte : la tâche n'y a pas été créée. L'agent a été prévenu."
        },
        ProposalWords::RetryValue => {
            "{{attempts}} nouvelles tentatives, à {{minutes}} minutes d'intervalle"
        },
    }
}
