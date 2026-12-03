//! What the Brain section says in French.

use super::BrainSay;

#[must_use]
pub(super) const fn text(key: BrainSay) -> &'static str {
    match key {
        BrainSay::Disabled => "Le cerveau n'est pas activé sur cette instance.",
        BrainSay::SignIn => "Reconnectez-vous pour lire le cerveau.",
        BrainSay::Forbidden => "Ce compte ne peut pas faire cela sur l'instance.",
        BrainSay::NotFound => "L'instance ne le détient plus.",
        BrainSay::Erased => "Ce fait a été effacé.",
        BrainSay::Conflict => {
            "Le fait a changé avant l'arrivée de la demande. Relisez-le et réessayez."
        },
        BrainSay::Invalid => "L'instance a refusé ce qui a été envoyé.",
        BrainSay::Limit => "L'instance a demandé à cet appareil d'attendre avant de réessayer.",
        BrainSay::Unreachable => "L'instance est injoignable.",
        BrainSay::Unexpected => "La réponse de l'instance n'a pas pu être lue.",
        BrainSay::WithheldHere => "{{what}} n'est pas encore disponible sur cet appareil.",
        BrainSay::CanFacts => "La lecture des faits",
        BrainSay::CanProposals => "La lecture des propositions",
        BrainSay::CanChanges => "La modification des faits",
        BrainSay::DidConfirm => "Fait confirmé.",
        BrainSay::DidDispute => "Contestation enregistrée.",
        BrainSay::DidRetract => "Fait retiré.",
        BrainSay::DidPin => "Fait épinglé.",
        BrainSay::DidUnpin => "Fait désépinglé.",
        BrainSay::DidEnter => "Envoyé. Le fait apparaît une fois que l'instance l'a intégré.",
        BrainSay::DidEdit => "Champs enregistrés.",
        BrainSay::DidErase => "Fait effacé.",
        BrainSay::DidApprove => "Proposition approuvée.",
        BrainSay::DidReject => "Proposition rejetée.",
        BrainSay::NeedKind => "Indiquez le type de fait.",
        BrainSay::NeedSubject => {
            "Écrivez le sujet sous la forme type:nom, par exemple client:acme."
        },
        BrainSay::NeedFields => "Ajoutez au moins un champ.",
        BrainSay::BadField => "La ligne {{line}} n'est pas écrite sous la forme nom: valeur.",
        BrainSay::NeedReason => "Dites pourquoi vous contestez ce fait.",
    }
}
