//! Why an Artifacts request did not go through, as the block names it.

use super::words::ArtifactSay;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum ArtifactProblem {
    #[error("withheld")]
    Withheld,
    #[error("unreadable")]
    Unreadable,
    #[error("stale")]
    Stale,
    #[error("not sent")]
    NotSent,
}

impl ArtifactProblem {
    #[must_use]
    pub const fn say(self) -> ArtifactSay {
        match self {
            Self::Withheld => ArtifactSay::Withheld,
            Self::Unreadable => ArtifactSay::Unreadable,
            Self::Stale => ArtifactSay::Stale,
            Self::NotSent => ArtifactSay::NotSent,
        }
    }
}
