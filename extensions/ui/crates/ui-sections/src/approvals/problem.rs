//! Why an Approvals request did not go through, as the page names it.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::ApprovalsSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApprovalsCapability {
    Queue,
    Detail,
    Lasting,
    Reason,
}

impl ApprovalsCapability {
    #[must_use]
    pub const fn words(self) -> ApprovalsSay {
        match self {
            Self::Queue => ApprovalsSay::CanQueue,
            Self::Detail => ApprovalsSay::CanDetail,
            Self::Lasting => ApprovalsSay::CanLasting,
            Self::Reason => ApprovalsSay::CanReason,
        }
    }
}

/// Why an Approvals request did not go through.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApprovalsProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: ApprovalsCapability },
    #[error("the request was already answered or has lapsed")]
    Lapsed,
    #[error("the instance cannot be reached")]
    Unreachable,
    #[error("the request is no longer waiting")]
    Gone,
    // Why: the instance's own sentence, shown as given.
    #[error("{0}")]
    Said(String),
}

impl ApprovalsProblem {
    // Why: the reason as the page states it; a withheld capability is named.
    #[must_use]
    pub fn text(&self, locale: Locale) -> String {
        match self {
            Self::Withheld { capability } => {
                ApprovalsSay::WithheldHere.say(locale, &[("what", capability.words().text(locale))])
            },
            Self::Lapsed => ApprovalsSay::Lapsed.text(locale).to_owned(),
            Self::Unreachable => ApprovalsSay::Unreachable.text(locale).to_owned(),
            Self::Gone => ApprovalsSay::Gone.text(locale).to_owned(),
            Self::Said(words) => words.clone(),
        }
    }
}
