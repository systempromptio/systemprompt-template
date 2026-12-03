//! What the knowledge section says in French.

use super::KnowledgeSay;

#[must_use]
pub(super) const fn text(key: KnowledgeSay) -> &'static str {
    match key {
        KnowledgeSay::WithheldHere => "Ce téléphone ne propose pas encore {{what}}.",
        KnowledgeSay::CanRead => "la lecture de la base de connaissances",
        KnowledgeSay::CanChange => "la modification de la base de connaissances",
        KnowledgeSay::SignIn => "Reconnectez-vous pour lire la base de connaissances.",
        KnowledgeSay::Forbidden => "Ce compte ne peut pas faire cela sur l'instance.",
        KnowledgeSay::NotFound => "L'instance ne le détient pas.",
        KnowledgeSay::Conflict => {
            "La page a changé avant l'arrivée de votre enregistrement. Rouvrez-la et refaites la modification."
        },
        KnowledgeSay::Taken => "Une page de ce nom existe déjà.",
        KnowledgeSay::Invalid => "L'instance a refusé ce qui a été envoyé.",
        KnowledgeSay::SearchOff => "La recherche n'est pas configurée sur cette instance.",
        KnowledgeSay::Unreachable => "L'instance est injoignable.",
        KnowledgeSay::Unexpected => "La réponse de l'instance n'a pas pu être lue.",
        KnowledgeSay::DidCreate => "Page ajoutée.",
        KnowledgeSay::DidSave => "Page enregistrée.",
        KnowledgeSay::DidBin => "Page mise à la corbeille.",
    }
}
