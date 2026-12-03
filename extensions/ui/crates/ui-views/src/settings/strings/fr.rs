//! The settings page's words in French.

use super::Words;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: Words) -> &'static str {
    match key {
        Words::Settings => "Réglages",
        Words::Sections => "Sections des réglages",
        Words::Back => "Retour aux réglages",
        Words::Saving => "Enregistrement",
        Words::RolledBack => "Modification non enregistrée",
        Words::NextSave => {
            "La valeur précédente est rétablie. Réessayez la modification ou contactez un administrateur."
        },
        Words::Retry => "Réessayer",
        Words::Unavailable => "Réglages indisponibles",
        Words::Address => "Adresse",
        Words::User => "Connecté en tant que",
        Words::Organisation => "Organisation",
        Words::Switch => "Changer d'instance",
        Words::SignOut => "Se déconnecter",
        Words::ActingTitle => "Agir en votre nom dans le Drive",
        Words::ActingBadgeOn => "Actif",
        Words::ActingRenewing => "Renouvellement de votre session",
        Words::ActingRenew => "Renouveler maintenant",
        Words::ActingCancel => "Annuler",
        Words::ActingOn => {
            "L'app peut agir en tant que {{person}} dans le Drive jusqu'à {{time}}. La session se renouvelle seule en arrière-plan."
        },
        Words::ActingSoon => {
            "L'app peut agir en tant que {{person}} dans le Drive jusqu'à {{time}}. Renouvelez-la maintenant pour ne pas devoir vous arrêter à ce moment-là."
        },
        Words::Fact => "{{name}} : {{value}}",
        Words::DefaultModel => "Modèle par défaut",
        Words::NoModels => {
            "L'instance ne propose aucun modèle à ce compte ; un administrateur peut en autoriser un."
        },
        Words::ModelLabel => "{{name}}, {{provider}}",
        Words::Rules => "Règles",
        Words::NoRules => "Aucune règle pour l'instant ; chaque appel d'outil demande d'abord.",
        Words::Remove => "Supprimer la règle",
        Words::AddTitle => "Nouvelle règle",
        Words::Permission => "Autorisation",
        Words::PermissionHint => "Un outil, comme bash, edit ou webfetch",
        Words::Pattern => "Motif",
        Words::PatternHint => "Ce qu'elle couvre, comme git * ou * pour tous les appels",
        Words::Action => "Action",
        Words::Add => "Ajouter la règle",
        Words::PermissionEmpty => "Nommez l'outil visé par la règle, comme bash ou edit.",
        Words::PermissionSpaces => {
            "Une autorisation tient en un mot ; retirez les espaces, comme dans webfetch."
        },
        Words::PatternEmpty => {
            "Indiquez ce que couvre la règle, ou écrivez * pour tous les appels."
        },
        Words::Duplicate => {
            "Une règle pour {{permission}} {{pattern}} existe déjà ; modifiez plutôt son action dans la liste."
        },
        Words::RuleLabel => "{{action}} : {{scope}}, {{source}}",
        Words::Servers => "Serveurs MCP",
        Words::NoServers => "Aucun serveur MCP n'est configuré pour ce projet.",
        Words::DefaultAgent => "Agent par défaut",
        Words::Subagents => "Sous-agents",
        Words::NoAgents => "Aucun agent n'est disponible dans ce projet.",
        Words::Skills => "Compétences",
        Words::NoSkills => "Aucune compétence n'est installée.",
        Words::NoDescription => "Aucune description",
        Words::SourceInstance => "Instance",
        Words::SourceProject => "Projet",
        Words::SourceBuiltIn => "Intégré",
        Words::Connecting => "Connexion en cours",
        Words::ConnectedOne => "Connecté, {{count}} outil",
        Words::ConnectedOther => "Connecté, {{count}} outils",
        Words::CouldNotStart => "Démarrage impossible",
        Words::NeedsSignIn => "Connexion requise",
        Words::TurnedOff => "Désactivé",
        Words::ServerFailed => "{{state}} : {{cause}}",
        Words::Listed => "{{name}}, {{source}}, {{what}}",
        Words::Push => "Notifications push",
        Words::PushAbout => "Approbations en attente, réponses et exécutions terminées",
        Words::NoPush => "Cet appareil ne reçoit pas les notifications de l'application.",
        Words::Search => "Rechercher un raccourci",
        Words::SearchHint => "Filtrer par action ou touche",
        Words::NoMatch => "Aucun raccourci ne correspond.",
        Words::ShortcutLabel => "{{action}} : {{keys}}",
        Words::Version => "Version",
        Words::Build => "Build",
        Words::Core => "Cœur",
        Words::Copy => "Copier le diagnostic",
        Words::CmdSignOut => "Se déconnecter de cette instance",
        Words::CmdModel => "Définir le modèle sélectionné par défaut",
        Words::CmdAgent => "Définir l'agent sélectionné par défaut",
        Words::CmdAction => "Choisir l'action de la nouvelle règle",
        Words::CmdAdd => "Ajouter la règle d'autorisation",
        Words::CmdRemove => "Supprimer la règle sélectionnée",
        Words::CmdTheme => "Changer le jeu de couleurs",
        Words::CmdBrand => "Changer de marque",
        Words::CmdRetry => "Recharger les réglages",
        Words::CmdBack => "Retour à la liste des réglages",
        Words::CmdOpen => "Ouvrir les réglages",
        Words::ManagedPolicy => {
            "Définie par la politique de l'instance, elle ne peut donc pas être supprimée ici"
        },
        Words::ManagedProject => {
            "Définie dans le fichier de réglages du projet ; modifiez-la là-bas"
        },
        Words::ManagedUser => {
            "Écrite sous forme de liste dans votre fichier de réglages ; modifiez-la là-bas"
        },
        Words::ManagedDefault => "Intégrée, elle ne peut donc pas être supprimée",
        Words::GroupWindow => "Fenêtre",
        Words::GroupConversation => "Conversation",
        Words::GroupComposer => "Zone de saisie",
        Words::GroupBrain => "Brain",
        Words::GroupDrive => "Drive",
        Words::GroupGovernance => "Gouvernance",
        Words::GroupInbox => "Boîte de réception",
        Words::GroupSignIn => "Connexion",
        Words::GroupApprovals => "Approbations",
        Words::GroupAgents => "Agents",
        Words::GroupStartRun => "Lancer une exécution",
        Words::GroupCancelRun => "Annuler une exécution",
        Words::GroupSchedules => "Planifications",
        Words::GroupArtifact => "Artefact",
    }
}
