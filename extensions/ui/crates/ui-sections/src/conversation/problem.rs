//! Why a Conversation request did not go through, as the page names it, and
//! what a host declares it cannot serve.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::words::ConversationSay;

/// Something a host may not be able to serve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConversationCapability {
    Rename,
    Archive,
    Delete,
    Stop,
    Copy,
    Artifacts,
    Mentions,
    Attachments,
    Models,
    Effort,
    Commands,
    Questions,
    Reviews,
    Retry,
    EditResend,
    Revert,
}

impl ConversationCapability {
    #[must_use]
    pub const fn words(self) -> ConversationSay {
        match self {
            Self::Rename => ConversationSay::CanRename,
            Self::Archive => ConversationSay::CanArchive,
            Self::Delete => ConversationSay::CanDelete,
            Self::Stop => ConversationSay::CanStop,
            Self::Copy => ConversationSay::CanCopy,
            Self::Artifacts => ConversationSay::CanArtifacts,
            Self::Mentions => ConversationSay::CanMentions,
            Self::Attachments => ConversationSay::CanAttachments,
            Self::Models => ConversationSay::CanModels,
            Self::Effort => ConversationSay::CanEffort,
            Self::Commands => ConversationSay::CanCommands,
            Self::Questions => ConversationSay::CanQuestions,
            Self::Reviews => ConversationSay::CanReviews,
            Self::Retry => ConversationSay::CanRetry,
            Self::EditResend => ConversationSay::CanEditResend,
            Self::Revert => ConversationSay::CanRevert,
        }
    }
}

/// What a host serves, declared before anything is drawn: a view draws no
/// control for a capability withheld here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Serves {
    withheld: Vec<ConversationCapability>,
}

impl Serves {
    #[must_use]
    pub fn all_but(withheld: &[ConversationCapability]) -> Self {
        Self {
            withheld: withheld.to_vec(),
        }
    }

    #[must_use]
    pub fn has(&self, capability: ConversationCapability) -> bool {
        !self.withheld.contains(&capability)
    }
}

/// Why a Conversation request did not go through.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConversationProblem {
    #[error("this host does not serve {capability:?}")]
    Withheld { capability: ConversationCapability },
    #[error("the instance cannot be reached")]
    Unreachable,
    #[error("the conversation is gone")]
    Gone,
    #[error("no agent is available")]
    NoAgent,
    // Why: the instance's own sentence, shown as given.
    #[error("{0}")]
    Said(String),
}

impl ConversationProblem {
    #[must_use]
    pub fn text(&self, locale: Locale) -> String {
        match self {
            Self::Withheld { capability } => ConversationSay::WithheldHere
                .say(locale, &[("what", capability.words().text(locale))]),
            Self::Unreachable => ConversationSay::Unreachable.text(locale).to_owned(),
            Self::Gone => ConversationSay::Gone.text(locale).to_owned(),
            Self::NoAgent => ConversationSay::NoAgent.text(locale).to_owned(),
            Self::Said(words) => words.clone(),
        }
    }
}
