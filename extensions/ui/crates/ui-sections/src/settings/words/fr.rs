//! What the Settings section says in French.

use super::SettingsSay;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: SettingsSay) -> &'static str {
    match key {
        SettingsSay::SecAccount => "Compte et instance",
        SettingsSay::SecModels => "Modèles et fournisseurs",
        SettingsSay::SecAgents => "Agents et compétences",
        SettingsSay::SecServers => "Serveurs MCP",
        SettingsSay::SecPermissions => "Règles d'autorisation",
        SettingsSay::SecAppearance => "Apparence",
        SettingsSay::SecNotifications => "Notifications",
        SettingsSay::SecShortcuts => "Raccourcis clavier",
        SettingsSay::SecUpdates => "Mises à jour",
        SettingsSay::SecAbout => "À propos",
        SettingsSay::ThisWindow => "cette fenêtre",
        SettingsSay::ThisPhone => "ce téléphone",
        SettingsSay::NoModels => {
            "Les modèles proposés par l'instance ne sont pas encore affichés sur {{device}}. Chaque agent utilise le modèle que l'instance lui attribue."
        },
        SettingsSay::NoDefaultModel => {
            "Un modèle par défaut ne peut pas encore être choisi sur {{device}}."
        },
        SettingsSay::NoAgents => {
            "Les agents de l'instance ne sont pas encore affichés sur {{device}}."
        },
        SettingsSay::NoDefaultAgent => {
            "Un agent par défaut ne peut pas encore être choisi sur {{device}}. Choisissez l'agent en démarrant une discussion."
        },
        SettingsSay::NoServers => {
            "Les serveurs MCP s'exécutent sur l'instance ou sur un ordinateur, jamais sur {{device}}. La liste de l'instance n'arrive pas encore sur {{device}}."
        },
        SettingsSay::NoPolicy => {
            "La politique est définie sur l'instance et n'est pas encore affichée sur {{device}}."
        },
        SettingsSay::NoApprovalDefault => {
            "La politique de l'instance décide de ce que fait un appel d'outil ; elle ne peut pas être modifiée sur {{device}}."
        },
        SettingsSay::NoScheme => {
            "Le jeu de couleurs ne peut pas encore être modifié sur {{device}}."
        },
        SettingsSay::NoColourTheme => {
            "Le thème de couleurs ne peut pas encore être modifié sur {{device}}."
        },
        SettingsSay::NoTextSize => {
            "La taille du texte ne peut pas encore être modifiée sur {{device}}."
        },
        SettingsSay::NoMotion => {
            "Les animations suivent le réglage du système sur {{device}} et ne peuvent pas encore être modifiées ici."
        },
        SettingsSay::NoLanguage => {
            "La langue suit celle du système sur {{device}} et ne peut pas encore être modifiée ici."
        },
        SettingsSay::NoPush => "Les notifications de l'application n'arrivent pas sur {{device}}.",
        SettingsSay::NoCategories => {
            "Tous les types de notification arrivent ensemble sur {{device}} ; les choisir n'est pas encore possible."
        },
        SettingsSay::NoInstances => {
            "Les instances connues de {{device}} n'ont pas pu être affichées."
        },
        SettingsSay::NoAddInstance => {
            "Une seule instance à la fois est conservée sur {{device}}. Déconnectez-vous, puis connectez-vous à l'autre instance."
        },
        SettingsSay::NoClipboard => "La copie n'est pas encore disponible sur {{device}}.",
        SettingsSay::NoLicences => {
            "Les licences open source ne sont pas encore fournies pour {{device}}."
        },
        SettingsSay::NoStore => {
            "La page de la boutique ne peut pas encore être ouverte depuis {{device}}. Mettez l'application à jour depuis la boutique."
        },
        SettingsSay::Offline => {
            "L'instance est injoignable depuis {{device}}. Vérifiez la connexion, puis réessayez."
        },
        SettingsSay::SignedOut => "Aucun compte n'est connecté sur {{device}}.",
        SettingsSay::NotKept => {
            "Le choix n'a pas pu être conservé sur {{device}} ; le précédent est rétabli."
        },
        SettingsSay::BadAddress => {
            "Saisissez l'adresse d'une instance, par exemple acme.example, pour la joindre depuis {{device}}."
        },
        SettingsSay::NoInstance => {
            "Aucune instance n'a répondu à {{device}} à cette adresse. Vérifiez-la, puis réessayez."
        },
        SettingsSay::SignOutFailed => {
            "La session sur {{device}} n'a pas pu être fermée. Réessayez."
        },
        SettingsSay::DeviceRefused => "Le système a refusé la demande sur {{device}}.",
        SettingsSay::Unread => "Lecture impossible sur {{device}}. Réessayez.",
        SettingsSay::NotSaved => "Modification non enregistrée",
        SettingsSay::NotCopied => "Diagnostic non copié",
        SettingsSay::NotOpened => "Ouverture impossible",
        SettingsSay::NotAllowed => "Notifications non activées",
        SettingsSay::Diagnostics => {
            "Version {{version}}\nBuild {{build}}\nCœur {{core}}\nInstance {{instance}}"
        },
    }
}
