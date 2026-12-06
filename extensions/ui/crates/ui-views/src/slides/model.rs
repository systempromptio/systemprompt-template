//! The deck as the host hands it over, read from the live replica: its
//! slides in order, each with its layout, shapes and speaker notes, a shape
//! with its kind, its frame in slide units and its paragraphs, and where the
//! other people editing it are.

use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::locale::Locale;

use super::geometry::DeckFrame;

/// The open presentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideDeck {
    pub name: String,
    pub locale: Locale,
    pub editable: bool,
    pub slides: Vec<DeckSlide>,
    pub peers: Vec<DeckPeer>,
}

/// One slide: its layout, its shapes back to front and its speaker notes.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the deck view's slide; ui-views links no files deck model
pub struct DeckSlide {
    pub id: DocumentNodeId,
    pub layout: DeckLayout,
    pub shapes: Vec<DeckShape>,
    pub notes: Vec<String>,
}

/// One shape on a slide.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the deck view's shape; ui-views links no files deck model
pub struct DeckShape {
    pub id: DocumentNodeId,
    pub kind: DeckShapeKind,
    pub frame: DeckFrame,
    pub src: Option<String>,
    pub paragraphs: Vec<DeckParagraph>,
}

/// One paragraph of a shape's text, by the block id core addresses it with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckParagraph {
    pub id: DocumentNodeId,
    pub text: String,
}

/// What a shape is; a kind the deck does not name keeps its spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeckShapeKind {
    Title,
    Body,
    Text,
    Rectangle,
    Ellipse,
    Line,
    Image,
    Table,
    Other(String),
}

impl DeckShapeKind {
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name {
            "title" | "ctrTitle" => Self::Title,
            "body" | "subTitle" => Self::Body,
            "text" => Self::Text,
            "rect" | "rectangle" | "roundRect" => Self::Rectangle,
            "ellipse" => Self::Ellipse,
            "line" | "straightConnector1" => Self::Line,
            "image" => Self::Image,
            "table" => Self::Table,
            other => Self::Other(other.to_owned()),
        }
    }

    // Why: an image, a table or an embedded object carries no text in the
    // replica; it moves, resizes and deletes, and its content stays as is.
    #[must_use]
    pub const fn locked(&self) -> bool {
        matches!(self, Self::Image | Self::Table | Self::Other(_))
    }

    #[must_use]
    pub const fn is_title(&self) -> bool {
        matches!(self, Self::Title)
    }
}

/// The layout a slide was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeckLayout {
    TitleAndContent,
    Title,
    Blank,
    Other(String),
}

impl DeckLayout {
    #[must_use]
    pub fn from_name(name: Option<&str>) -> Self {
        match name {
            Some("titleAndContent" | "obj") => Self::TitleAndContent,
            Some("title" | "titleOnly") => Self::Title,
            None | Some("blank") => Self::Blank,
            Some(other) => Self::Other(other.to_owned()),
        }
    }
}

/// Someone else with the deck open, and the shape their caret is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckPeer {
    pub name: String,
    pub shape: DocumentNodeId,
    pub agent: bool,
}

impl SlideDeck {
    #[must_use]
    pub fn slide(&self, at: usize) -> Option<&DeckSlide> {
        self.slides.get(at)
    }

    #[must_use]
    pub fn shape(&self, slide: usize, id: &DocumentNodeId) -> Option<&DeckShape> {
        self.slide(slide)?.shapes.iter().find(|s| &s.id == id)
    }
}

impl DeckShape {
    #[must_use]
    pub fn joined(&self) -> String {
        self.paragraphs
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
