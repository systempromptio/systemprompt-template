//! The share panel's words in French.

use super::ShareWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[expect(
    clippy::match_same_arms,
    reason = "two keys can read the same in this language and still differ in another"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Share => "Partager",
        W::ShareTitle => "Partager {{name}}",
        W::Invite => "Inviter par nom ou e-mail",
        W::InviteSend => "Inviter",
        W::People => "Personnes ayant accès",
        W::Loading => "Chargement des accès",
        W::You => "Vous",
        W::Owner => "Propriétaire",
        W::LevelView => "Lecture",
        W::LevelComment => "Commentaire",
        W::LevelEdit => "Modification",
        W::LevelShare => "Partage",
        W::LevelOf => "Accès de {{name}}",
        W::Remove => "Retirer l'accès",
        W::MakeOwner => "Rendre propriétaire",
        W::FromFolder => "Du dossier {{folder}}",
        W::ReasonYou => "Ce que vous changez ici est fait en votre nom.",
        W::ReasonSignIn => {
            "Connectez-vous pour agir en votre nom et changer qui a accès, ou changez-le dans Governance."
        },
        W::ReasonLevel => {
            "Votre accès ({{level}}) ne vous permet pas de partager ce document : son propriétaire le peut."
        },
        W::ReasonGovernance => {
            "Changez qui a accès dans Governance : vous seul pouvez partager ce document."
        },
        W::SignIn => "Se connecter",
        W::Governance => "Ouvrir dans Governance",
        W::CopyLink => "Copier le lien",
        W::Cancel => "Annuler",
        W::LinksTitle => "Lien public",
        W::LinksHint => "Toute personne ayant le lien peut lire ce document sans se connecter.",
        W::LinksExpiry => "Le lien expire",
        W::ReasonRefused => "Le partage n’est pas disponible depuis cette session : {{reason}}",
        W::LinksRefused => "Le lien n’a pas été créé : {{reason}}",
        W::LinksCreate => "Créer le lien",
        W::LinksNew => "Nouveau lien public",
        W::LinksOnce => "Copiez-le maintenant : il ne sera plus affiché.",
        W::LinksCopy => "Copier le lien public",
        W::LinksHide => "Terminé",
        W::LinksNone => "Aucun lien public actif",
        W::LinksExpires => "Expire le {{date}}",
        W::LinksNever => "Pas encore ouvert",
        W::LinksOpens => "Ouvert {{count}} fois, la dernière {{when}}",
        W::LinksProtected => "Mot de passe",
        W::LinksRevoke => "Révoquer",
        W::LinksConfirm => "Révoquer le lien",
        W::InvitesTitle => "Invitations",
        W::InvitesNone => "Aucune invitation en attente",
        W::InvitesPending => "En attente",
        W::InvitesClaimed => "Acceptée",
        W::InvitesExpires => "{{level}}, expire le {{date}}",
        W::InvitesRevoke => "Révoquer",
        W::InvitesConfirm => "Révoquer l'invitation",
        W::TransferTitle => "Transférer {{name}}",
        W::TransferText => "{{person}} en sera propriétaire. Vous gardez l'accès en modification.",
        W::TransferConfirm => "Transférer à {{person}}",
        W::CmdOpen => "Partager ce document",
        W::CmdClose => "Fermer le partage",
        W::CmdInvite => "Inviter les personnes nommées",
        W::CmdRoles => "Changer l'accès de cette personne",
        W::CmdSetRole => "Donner à cette personne la lecture seule",
        W::CmdRemove => "Retirer l'accès de cette personne",
        W::CmdTransfer => "Rendre cette personne propriétaire",
        W::CmdConfirmTransfer => "Transférer la propriété",
        W::CmdCancelTransfer => "Garder la propriété",
        W::CmdCreateLink => "Créer un lien public",
        W::CmdCopyNewLink => "Copier le nouveau lien public",
        W::CmdHideNewLink => "Masquer le nouveau lien public",
        W::CmdAskRevokeLink => "Révoquer ce lien public",
        W::CmdRevokeLink => "Confirmer la révocation du lien",
        W::CmdAskRevokeInvite => "Révoquer cette invitation",
        W::CmdRevokeInvite => "Confirmer la révocation de l'invitation",
        W::CmdCancelRevoke => "Le garder",
        W::CmdCopyDocument => "Copier le lien du document",
        W::CmdSignIn => "Se connecter pour partager en votre nom",
        W::CmdGovernance => "Ouvrir le partage dans Governance",
        W::OutsideOffer => {
            "{{email}} n’est pas encore dans l’entreprise : invitez cette personne à consulter, pendant {{days}} jours."
        },
        W::OutsideSend => "Inviter par e-mail",
        W::InviteMade => "Invitation pour {{email}}",
        W::InviteOnce => "Envoyez-la maintenant : son lien ne sera plus affiché.",
        W::InviteMail => "Envoyer par e-mail",
        W::InviteCopy => "Copier le lien d’invitation",
        W::InviteSubject => "{{name}}, partagé avec vous",
        W::InviteBody => "Bonjour,\n\nJe partage « {{name}} » avec vous :\n{{url}}\n",
        W::PersonUnavailable => {
            "Cette instance ne donne pas ici de session à votre nom : les changements partent au nom de l’application."
        },
        W::PersonEnded => {
            "Votre session personnelle a pris fin : connectez-vous en votre nom pour partager."
        },
        W::PersonOn => "Connecté en votre nom.",
        W::PersonRenewing => "Renouvellement de votre session personnelle.",
        W::History => "Historique des accès",
        W::RevokeAll => "Tout révoquer",
        W::OwnerWithheld => {
            "L’historique des accès et Tout révoquer ne sont pas encore dans cette application : utilisez Governance."
        },
        W::LinksRules => {
            "Un lien dure jusqu’à 30 jours. Un mot de passe, s’il y en a un, compte 8 caractères ou plus."
        },
        W::RuleDays => "Choisissez une expiration entre demain et dans 30 jours.",
        W::RulePassword => "Le mot de passe demande 8 caractères et 72 octets au plus.",
        W::CmdInviteEmail => "Inviter l’e-mail saisi depuis l’extérieur",
        W::CmdMailInvite => "Envoyer l’invitation par e-mail",
        W::CmdCopyInvite => "Copier le lien d’invitation",
        W::CmdHideInvite => "Masquer la nouvelle invitation",
    }
}
