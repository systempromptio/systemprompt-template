//! What the Brain section says in English.

use super::BrainSay;

#[must_use]
pub(super) const fn text(key: BrainSay) -> &'static str {
    match key {
        BrainSay::Disabled => "The brain is not enabled on this instance.",
        BrainSay::SignIn => "Sign in again to read the brain.",
        BrainSay::Forbidden => "This account may not do that on the instance.",
        BrainSay::NotFound => "The instance no longer holds it.",
        BrainSay::Erased => "This fact was erased.",
        BrainSay::Conflict => "The fact changed before this arrived. Read it again and retry.",
        BrainSay::Invalid => "The instance refused what was sent.",
        BrainSay::Limit => "The instance asked this device to wait before trying again.",
        BrainSay::Unreachable => "The instance cannot be reached.",
        BrainSay::Unexpected => "The instance's answer could not be read.",
        BrainSay::WithheldHere => "{{what}} is not available on this device yet.",
        BrainSay::CanFacts => "Reading facts",
        BrainSay::CanProposals => "Reading proposals",
        BrainSay::CanChanges => "Changing facts",
        BrainSay::DidConfirm => "Fact confirmed.",
        BrainSay::DidDispute => "Dispute recorded.",
        BrainSay::DidRetract => "Fact retracted.",
        BrainSay::DidPin => "Fact pinned.",
        BrainSay::DidUnpin => "Fact unpinned.",
        BrainSay::DidEnter => "Sent. The fact appears once the instance has taken it in.",
        BrainSay::DidEdit => "Fields saved.",
        BrainSay::DidErase => "Fact erased.",
        BrainSay::DidApprove => "Proposal approved.",
        BrainSay::DidReject => "Proposal rejected.",
        BrainSay::NeedKind => "Name the kind of fact.",
        BrainSay::NeedSubject => "Write the subject as kind:name, for example client:acme.",
        BrainSay::NeedFields => "Add at least one field.",
        BrainSay::BadField => "Line {{line}} is not written as name: value.",
        BrainSay::NeedReason => "Say why you dispute this fact.",
    }
}
