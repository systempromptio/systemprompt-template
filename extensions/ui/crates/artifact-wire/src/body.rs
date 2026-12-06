//! The typed body of a kept artifact.
//!
//! The text, table, list, chart and form kinds are JSON-compatible with the
//! engine's session artifact body, so a session artifact's body decodes here
//! unchanged; metrics, dashboard and image exist only in kept artifacts.

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Body {
    Text {
        markdown: String,
    },
    Table {
        columns: Vec<Column>,
        rows: Vec<Vec<Cell>>,
    },
    List {
        items: Vec<ListItem>,
    },
    Chart {
        kind: ChartKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        x_label: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        y_label: Option<String>,
        series: Vec<Series>,
    },
    Form {
        fields: Vec<FormField>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        submit_label: Option<String>,
    },
    Metrics {
        tiles: Vec<Tile>,
    },
    Dashboard {
        blocks: Vec<Block>,
    },
    Image {
        source: ImageSource,
        alt: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caption: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        width: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        height: Option<u32>,
    },
}

impl Body {
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::Text { .. } => "text",
            Self::Table { .. } => "table",
            Self::List { .. } => "list",
            Self::Chart { .. } => "chart",
            Self::Form { .. } => "form",
            Self::Metrics { .. } => "metrics",
            Self::Dashboard { .. } => "dashboard",
            Self::Image { .. } => "image",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate kept-artifact wire column; serde-only crate, no core models link
pub struct Column {
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub numeric: bool,
}

impl Column {
    pub fn new(key: impl Into<String>, label: impl Into<String>, numeric: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            numeric,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(untagged)]
pub enum Cell {
    Text(String),
    Number(f64),
    Bool(bool),
    Empty,
}

impl Cell {
    pub fn shown(&self) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Number(number) => number.to_string(),
            Self::Bool(flag) => flag.to_string(),
            Self::Empty => String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate kept-artifact wire list item; serde-only crate, no core models link
pub struct ListItem {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    Bar,
    Line,
    Pie,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
// Why: lint-ok: core-duplicate kept-artifact wire series; serde-only crate, no core models link
pub struct Series {
    pub name: String,
    pub points: Vec<Point>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
// Why: lint-ok: core-duplicate kept-artifact wire point; serde-only crate, no core models link
pub struct Point {
    pub label: String,
    pub value: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub key: String,
    pub label: String,
    pub kind: FieldControl,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FieldControl {
    Text,
    Multiline,
    Number,
    Select { options: Vec<String> },
    Checkbox,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    Higher,
    Lower,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    pub label: String,
    pub value: Cell,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good_when: Option<Polarity>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[serde(rename_all = "snake_case")]
pub enum BlockSpan {
    #[default]
    One,
    Two,
    Full,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Block {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub span: BlockSpan,
    pub body: Body,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ImageSource {
    Inline { media_type: String, base64: String },
    Document { id: String },
    Url { url: String },
}
