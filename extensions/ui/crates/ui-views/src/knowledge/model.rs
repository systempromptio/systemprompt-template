//! What every knowledge base view shares: how a read of it stands, where a
//! space's documents come from, and what the reader may do with them.

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::strings::KnowledgeWords as W;

/// How a read of the knowledge base stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum KnowledgeRead {
    #[default]
    Loading,
    Ready,
    Offline {
        saved: Option<String>,
    },
    Denied {
        rule: Option<String>,
    },
    Failed {
        cause: String,
    },
}

/// Where a space's documents come from.
///
/// A mirrored space is read-only for everyone, whatever the reader's level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpaceOrigin {
    #[default]
    Native,
    Managed,
    Mirror,
}

impl SpaceOrigin {
    #[must_use]
    pub const fn read_only(self) -> bool {
        matches!(self, Self::Mirror)
    }

    #[must_use]
    pub fn word(self, locale: Locale) -> &'static str {
        match self {
            Self::Native => W::OriginNative.text(locale),
            Self::Managed => W::OriginManaged.text(locale),
            Self::Mirror => W::OriginMirror.text(locale),
        }
    }
}

/// What the reader may do with a space or a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum KnowledgeRight {
    #[default]
    Read,
    Write,
    Manage,
}

impl KnowledgeRight {
    #[must_use]
    pub const fn can_write(self) -> bool {
        matches!(self, Self::Write | Self::Manage)
    }
}
