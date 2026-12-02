//! The credentials pane's words in French.

use super::CredentialsWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: CredentialsWords) -> &'static str {
    match key {
        CredentialsWords::Title => "Identifiants",
        CredentialsWords::Description => {
            "Les identifiants que vos routines utilisent pour cloner un dépôt ou joindre un serveur MCP. Un secret n'est plus jamais affiché une fois enregistré."
        },
        CredentialsWords::Saved => "Vos identifiants · {{count}}",
        CredentialsWords::Empty => "Aucun identifiant enregistré pour l'instant.",
        CredentialsWords::Loading => "Lecture de vos identifiants.",
        CredentialsWords::Offline => {
            "Vous êtes hors ligne. Vos identifiants s'afficheront à votre retour."
        },
        CredentialsWords::Refused => "Non autorisé : {{reason}}",
        CredentialsWords::Failed => "Vos identifiants n'ont pas pu être lus : {{cause}}",
        CredentialsWords::Retry => "Réessayer",
        CredentialsWords::Managed => "Géré",
        CredentialsWords::ManagedHint => {
            "Géré pour vous avec votre connexion. Il ne peut pas être révoqué ici."
        },
        CredentialsWords::Add => "Ajouter un identifiant",
        CredentialsWords::Kind => "Type d'identifiant",
        CredentialsWords::TypeGit => "Jeton Git",
        CredentialsWords::TypeGitHint => {
            "Clone un dépôt en HTTPS. Un jeton d'accès personnel en lecture (écriture si la routine pousse)."
        },
        CredentialsWords::TypeMcp => "Jeton de serveur MCP",
        CredentialsWords::TypeMcpHint => {
            "Permet à une routine de joindre un serveur MCP qui demande une clé. Un jeton, sans espaces."
        },
        CredentialsWords::TypeUrl => "Adresse de serveur MCP",
        CredentialsWords::TypeUrlHint => {
            "L'adresse complète d'un serveur MCP dont la clé est dans l'URL. Une URL https, sans espaces."
        },
        CredentialsWords::TypeGeneric => "Autre secret",
        CredentialsWords::TypeGenericHint => {
            "Tout autre secret dont une routine a besoin, fourni comme variable d'environnement. Au moins 6 caractères."
        },
        CredentialsWords::Label => "Nom",
        CredentialsWords::LabelHint => {
            "Lettres, chiffres, points, tirets et soulignés ; commence par une lettre ou un chiffre ; 63 caractères au plus. Les routines utilisent l'identifiant sous ce nom."
        },
        CredentialsWords::Secret => "Valeur secrète",
        CredentialsWords::SecretHint => "Elle n'est plus jamais affichée.",
        CredentialsWords::Save => "Enregistrer l'identifiant",
        CredentialsWords::Saving => "Enregistrement",
        CredentialsWords::Close => "Fermer",
        CredentialsWords::Revoke => "Révoquer",
        CredentialsWords::RevokeTitle => "Révoquer {{name}} ?",
        CredentialsWords::RevokeText => {
            "Les routines qui utilisent cet identifiant échoueront jusqu'à ce que vous l'enregistriez à nouveau."
        },
        CredentialsWords::ReplaceTitle => "{{name}} existe déjà ({{type}}). Remplacer sa valeur ?",
        CredentialsWords::ReplaceText => {
            "Les routines qui l'utilisent reçoivent la nouvelle valeur dès leur prochaine exécution."
        },
        CredentialsWords::Replace => "Remplacer",
        CredentialsWords::Keep => "Le garder",
        CredentialsWords::ExistsOther => {
            "{{name}} est déjà enregistré comme {{type}}. Révoquez-le d'abord, ou choisissez un autre nom."
        },
        CredentialsWords::Expired => "Expiré : enregistrez-le à nouveau",
        CredentialsWords::Missing => "Manquant : enregistrez-le à nouveau",
        CredentialsWords::Renew => "Enregistrer à nouveau",
        CredentialsWords::Grant => "Accorder à une routine",
        CredentialsWords::GrantTitle => "Accorder {{name}} à une routine",
        CredentialsWords::GrantNone => "Aucune routine à qui l'accorder.",
        CredentialsWords::UsedBy => "Utilisé par {{names}}",
        CredentialsWords::Unused => "Utilisé par aucune routine",
        CredentialsWords::Fault => "Non enregistré : {{cause}}",
        CredentialsWords::NameEmpty => "Saisissez un nom.",
        CredentialsWords::NameLong => "63 caractères au plus.",
        CredentialsWords::NameStart => "Commencez par une lettre ou un chiffre.",
        CredentialsWords::NameChars => "Uniquement lettres, chiffres, points, tirets et soulignés.",
        CredentialsWords::ValueEmpty => "Saisissez la valeur secrète.",
        CredentialsWords::ValueLong => "4096 caractères au plus.",
        CredentialsWords::ValueSpaces => "Un jeton MCP n'a pas d'espaces.",
        CredentialsWords::ValueUrl => "Une adresse MCP est une URL https, sans espaces.",
        CredentialsWords::ValueShort => "Au moins 6 caractères.",
        CredentialsWords::CmdAdd => "Ajouter un nouvel identifiant",
        CredentialsWords::CmdCloseAdd => "Fermer le nouvel identifiant",
        CredentialsWords::CmdGit => "En faire un jeton Git",
        CredentialsWords::CmdSave => "Enregistrer cet identifiant",
        CredentialsWords::CmdReplace => "Remplacer la valeur enregistrée",
        CredentialsWords::CmdRevoke => "Révoquer l'identifiant sélectionné",
        CredentialsWords::CmdConfirmRevoke => "Confirmer la révocation",
        CredentialsWords::CmdRenew => "Enregistrer à nouveau l'identifiant sélectionné",
        CredentialsWords::CmdGrant => "Accorder l'identifiant sélectionné à une routine",
        CredentialsWords::CmdGrantTo => "L'accorder à la routine sélectionnée",
        CredentialsWords::CmdDismiss => "Fermer la question",
        CredentialsWords::CmdRetry => "Relire les identifiants",
    }
}
