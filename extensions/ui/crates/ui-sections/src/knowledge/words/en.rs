//! What the knowledge section says in English.

use super::KnowledgeSay;

#[must_use]
pub(super) const fn text(key: KnowledgeSay) -> &'static str {
    match key {
        KnowledgeSay::WithheldHere => "This phone does not offer {{what}} yet.",
        KnowledgeSay::CanRead => "reading the knowledge base",
        KnowledgeSay::CanChange => "changing the knowledge base",
        KnowledgeSay::SignIn => "Sign in again to read the knowledge base.",
        KnowledgeSay::Forbidden => "This account may not do that on the instance.",
        KnowledgeSay::NotFound => "The instance does not hold it.",
        KnowledgeSay::Conflict => {
            "The page changed before your save arrived. Open it again and repeat the edit."
        },
        KnowledgeSay::Taken => "A page of that name is already there.",
        KnowledgeSay::Invalid => "The instance refused what was sent.",
        KnowledgeSay::SearchOff => "Search is not set up on this instance.",
        KnowledgeSay::Unreachable => "The instance cannot be reached.",
        KnowledgeSay::Unexpected => "The instance's answer could not be read.",
        KnowledgeSay::DidCreate => "Page added.",
        KnowledgeSay::DidSave => "Page saved.",
        KnowledgeSay::DidBin => "Page moved to the bin.",
    }
}
