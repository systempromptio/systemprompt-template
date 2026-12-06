//! The kinds a kept artifact adds to the session's five: a row of metric
//! tiles, a dashboard of blocks one level deep, and an image.

use super::body::{ArtifactBody, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Polarity {
    Higher,
    Lower,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub label: String,
    pub value: Value,
    pub unit: Option<String>,
    pub delta: Option<f64>,
    pub good_when: Option<Polarity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlockSpan {
    #[default]
    One,
    Two,
    Full,
}

#[derive(Debug, Clone, PartialEq)]
// lint-ok: duplicate-type the pure model of the artifact-wire spelling
pub struct Block {
    pub title: Option<String>,
    pub span: BlockSpan,
    pub body: ArtifactBody,
}

impl Block {
    // Why: a dashboard inside a dashboard is never drawn.
    #[must_use]
    pub const fn nested(&self) -> bool {
        matches!(self.body, ArtifactBody::Dashboard { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PictureSource {
    Inline { media_type: String, base64: String },
    Document(String),
    Url(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub source: PictureSource,
    pub alt: String,
    pub caption: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}
