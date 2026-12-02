//! What the editor's chrome shows: the caret block's style and marks, the
//! table the caret is in, the open menus, the saving state, the access and
//! the word count. The host fills it from the editor and the session.

use systemprompt_ui_components::anchored_popover::Anchor;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::mention_field::Person;

use super::words::ChromeWords as W;

/// The style of the block holding the caret.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockStyle {
    #[default]
    Paragraph,
    Heading1,
    Heading2,
    Heading3,
    Bulleted,
    Numbered,
    Quote,
    Code,
}

impl BlockStyle {
    pub const ALL: [Self; 8] = [
        Self::Paragraph,
        Self::Heading1,
        Self::Heading2,
        Self::Heading3,
        Self::Bulleted,
        Self::Numbered,
        Self::Quote,
        Self::Code,
    ];

    pub(crate) const fn word(self) -> W {
        match self {
            Self::Paragraph => W::Paragraph,
            Self::Heading1 => W::Heading1,
            Self::Heading2 => W::Heading2,
            Self::Heading3 => W::Heading3,
            Self::Bulleted => W::Bulleted,
            Self::Numbered => W::Numbered,
            Self::Quote => W::Quote,
            Self::Code => W::CodeBlock,
        }
    }

    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Paragraph => "paragraph",
            Self::Heading1 => "h1",
            Self::Heading2 => "h2",
            Self::Heading3 => "h3",
            Self::Bulleted => "bullet",
            Self::Numbered => "numbered",
            Self::Quote => "quote",
            Self::Code => "code-block",
        }
    }
}

/// An inline mark a selection can carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineMark {
    Bold,
    Italic,
    Underline,
    Strike,
    Code,
}

impl InlineMark {
    pub const ALL: [Self; 5] = [
        Self::Bold,
        Self::Italic,
        Self::Underline,
        Self::Strike,
        Self::Code,
    ];

    pub(crate) const fn word(self) -> W {
        match self {
            Self::Bold => W::Bold,
            Self::Italic => W::Italic,
            Self::Underline => W::Underline,
            Self::Strike => W::Strike,
            Self::Code => W::InlineCode,
        }
    }

    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::Underline => "underline",
            Self::Strike => "strike",
            Self::Code => "code",
        }
    }

    const fn bit(self) -> u8 {
        match self {
            Self::Bold => 1,
            Self::Italic => 2,
            Self::Underline => 4,
            Self::Strike => 8,
            Self::Code => 16,
        }
    }
}

/// The marks on the selection (or the caret's typing marks).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MarkSet(u8);

impl MarkSet {
    #[must_use]
    pub const fn with(self, mark: InlineMark) -> Self {
        Self(self.0 | mark.bit())
    }

    #[must_use]
    pub const fn has(self, mark: InlineMark) -> bool {
        self.0 & mark.bit() != 0
    }
}

/// A block the toolbar or the slash menu inserts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Insertion {
    Divider,
    PageBreak,
    Table,
}

impl Insertion {
    pub const ALL: [Self; 3] = [Self::Divider, Self::PageBreak, Self::Table];

    pub(crate) const fn word(self) -> W {
        match self {
            Self::Divider => W::Divider,
            Self::PageBreak => W::PageBreak,
            Self::Table => W::Table,
        }
    }

    pub(crate) const fn slug(self) -> &'static str {
        match self {
            Self::Divider => "divider",
            Self::PageBreak => "page-break",
            Self::Table => "table",
        }
    }
}

/// Where the document's edits stand with the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DocSave {
    #[default]
    Saved,
    Saving,
    Unsaved,
    Offline {
        queued: usize,
    },
    AccessChanged,
}

/// Why the body is read only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadReason {
    ViewOnly,
    CommentOnly,
    Revoked,
    Format,
}

/// Whether the reader may edit the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditAccess {
    #[default]
    Edit,
    ReadOnly(ReadReason),
}

impl EditAccess {
    #[must_use]
    pub const fn editable(self) -> bool {
        matches!(self, Self::Edit)
    }
}

/// The table holding the caret: its size and whether its first row heads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableSpot {
    pub rows: usize,
    pub cols: usize,
    pub header: bool,
}

/// A menu that follows the caret: what is typed after its trigger, the
/// highlighted row and where it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct CaretMenu {
    pub query: String,
    pub active: usize,
    pub at: Anchor,
}

/// The editor's chrome state, one per open document.
#[derive(Debug, Clone, Default)]
pub struct EditorChrome {
    pub locale: Locale,
    pub access: EditAccess,
    pub save: DocSave,
    pub style: BlockStyle,
    pub marks: MarkSet,
    pub link: Option<String>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub table: Option<TableSpot>,
    pub source: Option<String>,
    pub words: usize,
    pub styles_open: bool,
    pub more_open: bool,
    pub slash: Option<CaretMenu>,
    pub mention: Option<CaretMenu>,
    pub people: Vec<Person>,
}
