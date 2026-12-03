//! Every sentence the Brain section itself says, one table per language:
//! the failures it names, what a host cannot serve yet, what was done and
//! why a form is not sent.

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    /// A sentence the Brain section says.
    pub enum BrainSay {
        Disabled,
        SignIn,
        Forbidden,
        NotFound,
        Erased,
        Conflict,
        Invalid,
        Limit,
        Unreachable,
        Unexpected,
        WithheldHere,
        CanFacts,
        CanProposals,
        CanChanges,
        DidConfirm,
        DidDispute,
        DidRetract,
        DidPin,
        DidUnpin,
        DidEnter,
        DidEdit,
        DidErase,
        DidApprove,
        DidReject,
        NeedKind,
        NeedSubject,
        NeedFields,
        BadField,
        NeedReason,
    }
}

impl Catalogue for BrainSay {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}
