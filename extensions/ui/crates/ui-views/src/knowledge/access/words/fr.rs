//! The access panel's words in French.

use super::AccessWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Title => "Accès",
        W::LedeDocument => {
            "Le Brain décide qui peut ouvrir et modifier ce document. Vous : {{role}}."
        },
        W::LedeSpace => "Le Brain décide qui peut ouvrir et modifier cet espace. Vous : {{role}}.",
        W::Mirror => {
            "Lecture seule pour tout le monde ici, car le document est reflété depuis Git. L’accès en écriture se gère dans le dépôt."
        },
        W::LevelNone => "Aucun accès",
        W::LevelRead => "Peut lire",
        W::LevelWrite => "Peut modifier",
        W::LevelManage => "Peut gérer",
        W::Inherited => "Hérité",
        W::Explicit => "Explicite",
        W::FromSpace => "Depuis {{space}}",
        W::FromDoc => "Défini sur ce document",
        W::FromThisSpace => "Défini sur cet espace",
        W::KindUser => "Personne",
        W::KindRole => "Rôle",
        W::KindGroup => "Groupe",
        W::LevelOf => "Accès pour {{group}}",
        W::Revoke => "Retirer l’accès",
        W::Explain => "Pourquoi ?",
        W::ExplainOf => "Pourquoi {{name}} a cet accès",
        W::AddPerson => "Partager avec une personne",
        W::AddRole => "Partager avec un rôle",
        W::AddGroup => "Partager avec un groupe",
        W::AddKind => "Avec qui partager : {{kind}}",
        W::AddField => "Nommez qui reçoit l’accès",
        W::Add => "Partager",
        W::Pending => "Enregistrement",
        W::Failed => "La modification n’a pas été enregistrée : {{cause}}",
        W::Dismiss => "Ignorer",
        W::Empty => "Personne n’a encore accès ici, hors le propriétaire et les administrateurs.",
        W::Grants => "Qui a accès",
        W::Loading => "Chargement de qui a accès",
        W::Offline => "Hors ligne : voici qui avait accès au dernier chargement",
        W::RefusedTitle => "Vous ne pouvez pas voir qui a accès",
        W::RefusedCause => {
            "Seules les personnes qui peuvent gérer ce document voient sa liste d’accès."
        },
        W::RefusedNext => "Demandez à une personne qui le gère.",
        W::FailedTitle => "L’accès n’a pas été chargé",
        W::FailedNext => "Réessayez dans un instant.",
        W::Retry => "Réessayer",
        W::ReadOnly => {
            "Vous voyez qui a accès. Seules les personnes qui peuvent gérer ce document le modifient."
        },
        W::Inherit => "Hériter l’accès de {{from}}",
        W::InheritHint => "Qui a accès à {{from}} l’a aussi ici.",
        W::InheritOffTitle => "Ne plus hériter l’accès ?",
        W::InheritOffText => {
            "{{name}} ne prend plus l’accès de {{from}}. Copiez ce qui est hérité pour garder les mêmes personnes, ou repartez de ses seuls droits."
        },
        W::InheritCopy => "Copier l’accès hérité",
        W::InheritEmpty => "Repartir de zéro",
        W::Cancel => "Annuler",
        W::ExplainNone => "{{name}} n’a pas accès ici.",
        W::ExplainLevel => "{{name}} : {{level}}",
        W::ExplainStep => "{{via}} : {{level}}",
        W::ViaOwn => "Accordé sur ce document",
        W::ViaInherited => "Hérité de {{from}}",
        W::ViaRole => "Par le rôle {{name}}",
        W::ViaGroup => "Par le groupe {{name}}",
        W::ViaOwner => "Possède l’espace",
        W::ViaAdmin => "Est administrateur",
        W::ViaCut => "Aucun accès défini sur {{from}} coupe l’héritage",
        W::Close => "Fermer",
        W::CmdRetry => "Recharger l’accès",
        W::CmdLevels => "Modifier l’accès de l’entrée active",
        W::CmdSetLevel => "Mettre l’entrée active en lecture",
        W::CmdRevoke => "Retirer l’accès de l’entrée active",
        W::CmdKinds => "Choisir avec qui partager",
        W::CmdAdd => "Partager avec la personne nommée",
        W::CmdInheritOn => "Hériter de nouveau l’accès",
        W::CmdInheritOff => "Ne plus hériter l’accès",
        W::CmdCancelInherit => "Continuer d’hériter l’accès",
        W::CmdExplain => "Expliquer l’accès de la personne active",
        W::CmdCloseExplain => "Fermer l’explication de l’accès",
        W::CmdDismiss => "Ignorer la modification échouée",
    }
}
