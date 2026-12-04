//! Why a knowledge request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::KnowledgeSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    Reading,
    Changes,
}

impl Capability {
    #[must_use]
    pub const fn words(self) -> KnowledgeSay {
        match self {
            Self::Reading => KnowledgeSay::CanRead,
            Self::Changes => KnowledgeSay::CanChange,
        }
    }
}

/// Why a knowledge request did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum KnowledgeProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: Capability },
    #[error("the session's sign-in was refused")]
    SignIn,
    #[error("the instance does not let this account do that")]
    Forbidden,
    #[error("the instance does not hold it")]
    NotFound,
    #[error("the page changed before the save arrived")]
    Conflict,
    #[error("a page of that name is already there")]
    Taken,
    #[error("the instance refused what was sent")]
    Invalid,
    #[error("the instance has no search to run")]
    SearchOff,
    #[error("the instance cannot be reached")]
    Unreachable,
    #[error("the instance's answer could not be read")]
    Unexpected,
}

impl KnowledgeProblem {
    // Why: a reason that stands until the host changes; the page states it
    // in place of a retry.
    #[must_use]
    pub const fn is_standing(self) -> bool {
        matches!(self, Self::Withheld { .. })
    }

    // Why: the instance holds no knowledge base for this account: nothing
    // failed, and asking again later may find one.
    #[must_use]
    pub const fn is_absent(self) -> bool {
        matches!(self, Self::NotFound)
    }

    #[must_use]
    pub fn text(self, locale: Locale) -> String {
        let key = match self {
            Self::Withheld { capability } => {
                return KnowledgeSay::WithheldHere
                    .say(locale, &[("what", capability.words().text(locale))]);
            },
            Self::SignIn => KnowledgeSay::SignIn,
            Self::Forbidden => KnowledgeSay::Forbidden,
            Self::NotFound => KnowledgeSay::NotFound,
            Self::Conflict => KnowledgeSay::Conflict,
            Self::Taken => KnowledgeSay::Taken,
            Self::Invalid => KnowledgeSay::Invalid,
            Self::SearchOff => KnowledgeSay::SearchOff,
            Self::Unreachable => KnowledgeSay::Unreachable,
            Self::Unexpected => KnowledgeSay::Unexpected,
        };
        key.text(locale).to_owned()
    }
}
