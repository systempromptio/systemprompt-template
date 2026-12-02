//! What a block is and how it is keyed.

/// A block's stable key: given by the document source, or minted by the
/// editor for a block it made (the high bit set), which the source maps to
/// its own id when it applies the operation that made it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockKey(pub u64);

impl BlockKey {
    pub const MINTED: u64 = 1 << 63;
}

/// What a block is drawn and edited as.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BlockKind {
    Paragraph,
    Heading { level: u8 },
    Bullet { level: u8 },
    Ordered { level: u8 },
    Todo { level: u8, checked: bool },
    Quote,
    Code { language: Option<String> },
    Divider,
    PageBreak,
    Row { table: BlockKey, header: bool },
    Image { alt: Option<String> },
    Opaque { label: String },
}

pub(crate) const MAX_LEVEL: u8 = 6;

impl BlockKind {
    // Why: a divider, a page break, an image and an opaque block are one
    // atom: no text, no field; the caret stands on them whole.
    #[must_use]
    pub const fn is_atom(&self) -> bool {
        matches!(
            self,
            Self::Divider | Self::PageBreak | Self::Image { .. } | Self::Opaque { .. }
        )
    }

    #[must_use]
    pub const fn is_row(&self) -> bool {
        matches!(self, Self::Row { .. })
    }

    #[must_use]
    pub const fn level(&self) -> Option<u8> {
        match self {
            Self::Bullet { level } | Self::Ordered { level } | Self::Todo { level, .. } => {
                Some(*level)
            },
            _ => None,
        }
    }

    #[must_use]
    pub fn with_level(&self, level: u8) -> Self {
        let level = level.clamp(1, MAX_LEVEL);
        match self {
            Self::Bullet { .. } => Self::Bullet { level },
            Self::Ordered { .. } => Self::Ordered { level },
            Self::Todo { checked, .. } => Self::Todo {
                level,
                checked: *checked,
            },
            other => other.clone(),
        }
    }

    // Why: the kind Return gives the block after this one: a heading is
    // followed by a paragraph, a list by the same list (a ticked todo by an
    // open one), anything else by its own kind.
    #[must_use]
    pub fn next(&self) -> Self {
        match self {
            Self::Heading { .. }
            | Self::Divider
            | Self::PageBreak
            | Self::Image { .. }
            | Self::Opaque { .. } => Self::Paragraph,
            Self::Todo { level, .. } => Self::Todo {
                level: *level,
                checked: false,
            },
            other => other.clone(),
        }
    }

    #[must_use]
    pub const fn is_list(&self) -> bool {
        self.level().is_some()
    }
}
