//! The grouped Settings pages' words in French.

use super::PageWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: PageWords) -> &'static str {
    match key {
        PageWords::SignedInAs => "Connecté en tant que",
        PageWords::SignedIn => "Connecté",
        PageWords::Organisation => "Organisation",
        PageWords::GroupInstance | PageWords::OnInstance => "Instance",
        PageWords::Name => "Nom",
        PageWords::Address => "Adresse",
        PageWords::Sync => "Synchronisation",
        PageWords::Synced | PageWords::UpToDate => "À jour",
        PageWords::Syncing => "Synchronisation en cours",
        PageWords::SyncWaiting => "En attente de synchronisation",
        PageWords::SyncOffline => "Hors ligne",
        PageWords::SyncSignedOut => "Déconnecté",
        PageWords::SwitchInstance => "Changer d'instance",
        PageWords::SignOut => "Se déconnecter",
        PageWords::SignOutNote => {
            "La déconnexion retire la connexion de {{device}}. Vos sessions restent sur l'instance."
        },
        PageWords::DefaultModel => "Modèle par défaut",
        PageWords::DefaultModelNote => "Chaque nouvelle session démarre avec ce modèle.",
        PageWords::NoModelsOffered => {
            "L'instance ne propose aucun modèle à ce compte ; un administrateur peut en admettre un."
        },
        PageWords::Agents => "Agents",
        PageWords::AgentsNote => {
            "L'agent avec lequel une nouvelle discussion démarre. Chacun travaille sous la politique de l'instance."
        },
        PageWords::NoAgentsOffered => "L'instance ne propose aucun agent à ce compte.",
        PageWords::Servers => "Serveurs",
        PageWords::ServersNote => {
            "Les serveurs MCP s'exécutent sur l'instance ou sur un ordinateur. Ils sont affichés sur {{device}}, qui ne peut ni les démarrer ni les arrêter."
        },
        PageWords::NoServersOffered => "L'instance ne fournit aucun serveur MCP.",
        PageWords::OnDevice => "Cet appareil",
        PageWords::Connecting => "Connexion",
        PageWords::ToolOne => "Connecté, {{count}} outil",
        PageWords::ToolOther => "Connecté, {{count}} outils",
        PageWords::CouldNotStart => "Démarrage impossible : {{cause}}",
        PageWords::NeedsSignIn => "Connexion requise",
        PageWords::TurnedOff | PageWords::Off => "Désactivé",
        PageWords::Policy => "Politique",
        PageWords::SetBy => "Définie par",
        PageWords::Rules => "Règles",
        PageWords::PolicyNote => {
            "La politique sous laquelle {{device}} fonctionne est définie sur l'instance et s'applique à chaque appel d'outil."
        },
        PageWords::ApprovalHeader => "Quand aucune règle ne s'applique",
        PageWords::ApprovalAsk => "Demander d'abord",
        PageWords::ApprovalAllow => "Autoriser",
        PageWords::ApprovalDeny => "Refuser",
        PageWords::ApprovalNote => "Un appel qui demande d'abord vous attend dans Approbations.",
        PageWords::Scheme => "Jeu de couleurs",
        PageWords::SchemeNote => "Système suit l'apparence définie pour {{device}}.",
        PageWords::System => "Système",
        PageWords::Light => "Clair",
        PageWords::Dark => "Sombre",
        PageWords::TextSize => "Taille du texte",
        PageWords::SizeSmall => "Petite",
        PageWords::SizeDefault => "Par défaut",
        PageWords::SizeLarge => "Grande",
        PageWords::SizeLarger => "Plus grande",
        PageWords::SizeLargest => "Très grande",
        PageWords::Motion => "Animations",
        PageWords::MotionReduced => "Réduites",
        PageWords::MotionFull => "Complètes",
        PageWords::MotionNote => {
            "Réduites limite les animations au minimum ; Système suit le réglage de {{device}}."
        },
        PageWords::Language => "Langue",
        PageWords::ColourTheme => "Thème de couleurs",
        PageWords::Permission => "Autorisation",
        PageWords::Allowed => "Autorisé",
        PageWords::NotAllowed => "Non autorisé",
        PageWords::NotAsked => "Pas encore demandé",
        PageWords::NotKnown => "Pas encore connu",
        PageWords::AllowPush => "Autoriser les notifications",
        PageWords::OpenSystemSettings => "Ouvrir les réglages du système",
        PageWords::DeniedNote => {
            "Les notifications de l'application sont désactivées dans les réglages du système de {{device}}."
        },
        PageWords::PermissionNote => {
            "Le système décide si l'application peut notifier sur {{device}}."
        },
        PageWords::Push => "Notifications push",
        PageWords::PushNote => {
            "Les approbations en attente, les réponses et les exécutions terminées arrivent sur {{device}} quand l'application n'est pas au premier plan."
        },
        PageWords::Categories => "Ce qui arrive",
        PageWords::CatApprovals => "Approbations",
        PageWords::CatReplies => "Réponses",
        PageWords::CatRuns => "Exécutions",
        PageWords::CatMentions => "Mentions",
        PageWords::On => "Activé",
        PageWords::Version => "Version",
        PageWords::Build => "Build",
        PageWords::Core => "Cœur",
        PageWords::Status => "État",
        PageWords::UpdateAvailable => "Mise à jour disponible",
        PageWords::UpdateRequired => "Mise à jour requise",
        PageWords::MinimumNote => {
            "L'instance exige la version {{version}} ou ultérieure sur {{device}}."
        },
        PageWords::OpenStore => "Ouvrir la boutique",
        PageWords::UpdatesNote => {
            "Les nouvelles versions arrivent sur {{device}} par sa boutique d'applications."
        },
        PageWords::CopyDiagnostics => "Copier le diagnostic",
        PageWords::Copied => "Copié",
        PageWords::CopyNote => {
            "La version, le build, le cœur et l'adresse de l'instance, pour une demande d'assistance. Aucun identifiant n'est copié."
        },
        PageWords::Licences => "Licences open source",
        PageWords::Instances => "Instances",
        PageWords::AddInstance => "Ajouter une instance",
        PageWords::AddressLabel => "Adresse de l'instance",
        PageWords::AddressHint => "acme.example",
        PageWords::Continue => "Continuer",
        PageWords::Cancel => "Annuler",
        PageWords::SignOutAsk => "Se déconnecter de {{instance}} ?",
        PageWords::SignOutBody => {
            "La connexion est retirée de {{device}}. Reconnectez-vous pour utiliser l'instance."
        },
        PageWords::SigningOut => "Déconnexion",
        PageWords::Loading => "Chargement",
        PageWords::Retry => "Réessayer",
        PageWords::Checked => "{{name}}, choisi",
        PageWords::Fact => "{{name}} : {{value}}",
        PageWords::ApprovalUnknown => {
            "L'instance n'indique pas à {{device}} ce qui se passe quand aucune règle ne s'applique."
        },
    }
}
