//! Why a Brain request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::BrainSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BrainCapability {
    Facts,
    Proposals,
    Changes,
}

impl BrainCapability {
    #[must_use]
    pub const fn words(self) -> BrainSay {
        match self {
            Self::Facts => BrainSay::CanFacts,
            Self::Proposals => BrainSay::CanProposals,
            Self::Changes => BrainSay::CanChanges,
        }
    }
}

/// Why a Brain request did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum BrainProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: BrainCapability },
    #[error("the instance has not enabled the brain")]
    Disabled,
    #[error("the session's sign-in was refused")]
    SignIn,
    #[error("the instance does not let this account do that")]
    Forbidden,
    #[error("the instance no longer holds it")]
    NotFound,
    #[error("the fact was erased")]
    Erased,
    #[error("the fact changed before the request arrived")]
    Conflict,
    #[error("the instance refused what was sent")]
    Invalid,
    #[error("the instance asked this device to wait")]
    Limit,
    #[error("the instance cannot be reached")]
    Unreachable,
    #[error("the instance's answer could not be read")]
    Unexpected,
}

impl BrainProblem {
    // Why: a reason that stands until the host or the instance changes; the
    // page states it in place of a retry.
    #[must_use]
    pub const fn is_standing(self) -> bool {
        matches!(self, Self::Withheld { .. } | Self::Disabled)
    }

    #[must_use]
    pub fn text(self, locale: Locale) -> String {
        let key = match self {
            Self::Withheld { capability } => {
                return BrainSay::WithheldHere
                    .say(locale, &[("what", capability.words().text(locale))]);
            },
            Self::Disabled => BrainSay::Disabled,
            Self::SignIn => BrainSay::SignIn,
            Self::Forbidden => BrainSay::Forbidden,
            Self::NotFound => BrainSay::NotFound,
            Self::Erased => BrainSay::Erased,
            Self::Conflict => BrainSay::Conflict,
            Self::Invalid => BrainSay::Invalid,
            Self::Limit => BrainSay::Limit,
            Self::Unreachable => BrainSay::Unreachable,
            Self::Unexpected => BrainSay::Unexpected,
        };
        key.text(locale).to_owned()
    }
}
