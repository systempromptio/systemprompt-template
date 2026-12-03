//! The sign-in flow's words in French.

use super::SignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: SignInWords) -> &'static str {
    match key {
        SignInWords::Flow => "Connexion",
        SignInWords::Welcome => "Bienvenue dans Enterprise Demo",
        SignInWords::WelcomeBody => {
            "Connectez-vous à l'instance de votre organisation pour démarrer une session encadrée."
        },
        SignInWords::Begin => "Commencer",
        SignInWords::Instance => "Votre instance",
        SignInWords::Address => "Adresse de l'instance",
        SignInWords::AddressHelp => "L'adresse que votre administrateur vous a donnée.",
        SignInWords::Known => "Utilisées sur cet appareil",
        SignInWords::Continue => "Continuer",
        SignInWords::Checking => "Vérification de l'instance",
        SignInWords::Browser => "Connectez-vous avec votre navigateur",
        SignInWords::OpenBrowser => "Ouvrir le navigateur",
        SignInWords::Waiting => "En attente du navigateur",
        SignInWords::WaitingBody => {
            "Terminez la connexion sur la page qui s'est ouverte. Cette fenêtre passe à la suite d'elle-même."
        },
        SignInWords::Code => "Votre code",
        SignInWords::CodeBody => {
            "Saisissez ce code sur la page de connexion quand elle le demande."
        },
        SignInWords::Copy => "Copier le code",
        SignInWords::Back => "Retour",
        SignInWords::Success => "Connecté",
        SignInWords::OpenApp => "Ouvrir Enterprise Demo",
        SignInWords::Retry => "Réessayer",
        SignInWords::Other => "Utiliser une autre instance",
        SignInWords::BrowserBody => {
            "{{instance}} vous connecte sur une page de votre navigateur : votre mot de passe ne passe jamais par cette application."
        },
        SignInWords::SuccessBody => {
            "Vous êtes connecté à {{instance}}. Sa politique encadre désormais chaque session ici."
        },
        SignInWords::AddressEmpty => "Saisissez une adresse, par exemple acme.systemprompt.io.",
        SignInWords::AddressNotAnInstance => {
            "Aucune instance ne répond à cette adresse. Vérifiez l'orthographe ou demandez-la à votre administrateur."
        },
        SignInWords::UnreachableTitle => "Instance injoignable",
        SignInWords::UnreachableCause => "{{address}} n'a pas répondu",
        SignInWords::UnreachableNext => "Vérifiez l'adresse et votre connexion, puis réessayez.",
        SignInWords::RefusedTitle => "Connexion refusée",
        SignInWords::RefusedCause => "L'instance n'a pas accepté cette connexion",
        SignInWords::RefusedNext => {
            "Réessayez, ou demandez à votre administrateur de vérifier votre compte."
        },
        SignInWords::ExpiredTitle => "Code expiré",
        SignInWords::ExpiredCause => "La connexion a duré plus longtemps que la validité du code",
        SignInWords::ExpiredNext => "Réessayez pour obtenir un nouveau code.",
        SignInWords::OfflineTitle => "Hors ligne",
        SignInWords::OfflineCause => "Cet appareil n'a pas de connexion",
        SignInWords::OfflineNext => {
            "Connectez-vous à un réseau ; la connexion reprend quand vous réessayez."
        },
        SignInWords::IncompatibleTitle => "Mise à jour requise",
        SignInWords::IncompatibleCause => {
            "Cette application est plus ancienne que ce que l'instance accepte"
        },
        SignInWords::IncompatibleNext => {
            "Installez la dernière version de cette application, puis connectez-vous."
        },
        SignInWords::RateLimitedTitle => "Trop de tentatives",
        SignInWords::RateLimitedCause => "L'instance a demandé à cet appareil de patienter",
        SignInWords::RateLimitedNext => "Attendez une minute, puis réessayez.",
        SignInWords::InsecureTitle => "Aucun endroit sûr pour conserver la connexion",
        SignInWords::InsecureCause => {
            "Le coffre sécurisé de cet appareil (le trousseau du système) est verrouillé ou indisponible"
        },
        SignInWords::InsecureNext => {
            "Déverrouillez ou activez le trousseau du système, puis réessayez."
        },
        SignInWords::NoHostTitle => "Pas de connexion de bureau ici",
        SignInWords::NoHostCause => "Cette instance ne fournit pas l'application de bureau",
        SignInWords::NoHostNext => {
            "Saisissez l'adresse d'une instance qui la fournit, ou demandez à votre administrateur de l'activer."
        },
        SignInWords::NotEnabledTitle => "Non activée pour vous",
        SignInWords::NotEnabledCause => {
            "Cette instance n'a pas activé l'application de bureau pour votre compte"
        },
        SignInWords::NotEnabledNext => {
            "Demandez à votre administrateur de l'activer pour vous, puis réessayez."
        },
        SignInWords::UnexpectedTitle => "Connexion interrompue",
        SignInWords::UnexpectedCause => "La connexion n'a pas pu être conservée sur cet appareil",
        SignInWords::UnexpectedNext => {
            "Réessayez ; si elle s'interrompt encore, contactez votre administrateur."
        },
        SignInWords::CleartextTitle => "Adresse non chiffrée refusée",
        SignInWords::CleartextCause => {
            "{{address}} est une adresse http simple, à laquelle cette application n'envoie pas de connexion"
        },
        SignInWords::CleartextNext => "Saisissez l'adresse https de l'instance.",
        SignInWords::CertificateTitle => "Certificat refusé",
        SignInWords::CertificateCause => {
            "{{address}} a présenté un certificat auquel cet appareil ne fait pas confiance"
        },
        SignInWords::CertificateNext => {
            "Vérifiez l'adresse, ou interrogez votre administrateur sur le certificat de l'instance."
        },
        SignInWords::UpdateFailedTitle => "Mise à jour interrompue",
        SignInWords::UpdateFailedNext => {
            "Si elle s'interrompt encore, demandez la mise à jour à votre administrateur."
        },
        SignInWords::Fact => "{{label}} : {{value}}",
        SignInWords::Sentence => "{{cause}}.",
        SignInWords::CauseAndNext => "{{cause}}. {{next}}",
        SignInWords::Update => "Obtenir la mise à jour",
        SignInWords::UpdateTitle => "Mettez à jour cette application pour vous connecter",
        SignInWords::Updating => "Mise à jour de cette application",
        SignInWords::ThisApp => "Cette application",
        SignInWords::InstanceAccepts => "L'instance accepte",
        SignInWords::CheckAgain => "Vérifier à nouveau",
        SignInWords::AskAdmin => "Demandez la mise à jour à votre administrateur.",
        SignInWords::UpdatingFetching => {
            "Récupération de la mise à jour depuis votre instance. L'application redémarre d'elle-même."
        },
        SignInWords::UpdatingPercent => {
            "Téléchargement et vérification de la mise à jour ({{percent}} %). L'application redémarre d'elle-même."
        },
        SignInWords::OrLater => "{{floor}} ou ultérieure",
        SignInWords::PitchHead => "Un seul système d'IA, partout où vous travaillez.",
        SignInWords::PitchIntegrated => {
            "Intégré. Une connexion et une politique sur le bureau, le téléphone, le web et le terminal."
        },
        SignInWords::PitchPersonal => "Personnel. Vos modèles, vos compétences, vos agents.",
        SignInWords::PitchSecure => "Sécurisé. Vérifié avant de s'exécuter, consigné après.",
        SignInWords::BrandFoot => {
            "Enterprise Demo {{version}} · Version de démonstration, sous licence systemprompt.io"
        },
        SignInWords::Cancel => "Annuler",
        SignInWords::DeniedTitle => "Refusée dans le navigateur",
        SignInWords::DeniedCause => "La connexion a été refusée dans le navigateur",
        SignInWords::DeniedNext => "Réessayez et acceptez la connexion sur la page qui s'ouvre.",
        SignInWords::AccountsTitle => "Comptes non chargés",
        SignInWords::AccountsCause => {
            "Cette application n'a pas pu charger les comptes conservés sur cet appareil"
        },
        SignInWords::AccountsNext => "Réessayez.",
        SignInWords::Choose => "Choisissez une instance",
        SignInWords::ChooseBody => {
            "Choisissez l'instance avec laquelle travaille cet espace. Vous pourrez en ajouter d'autres plus tard dans les Paramètres."
        },
        SignInWords::ChooseList => "Instance",
        SignInWords::Finish => "Terminer",
        SignInWords::Finalizing => "Finalisation de la configuration",
        SignInWords::FinalizingBody => {
            "Synchronisation de vos skills et agents ({{synced}}/{{total}})"
        },
        SignInWords::SkillsOne => "{{count}} skill",
        SignInWords::SkillsOther => "{{count}} skills",
        SignInWords::AgentsOne => "{{count}} agent",
        SignInWords::AgentsOther => "{{count}} agents",
        SignInWords::ServersOne => "{{count}} serveur MCP",
        SignInWords::ServersOther => "{{count}} serveurs MCP",
        SignInWords::Counts => "{{skills}} · {{agents}} · {{servers}}",
    }
}
