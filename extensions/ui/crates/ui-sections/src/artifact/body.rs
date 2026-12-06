//! What an artifact holds, as the section reads it: text, a table, a list,
//! a chart or a form. Hosts map their stored bodies onto these.

use std::fmt;

use super::kinds::{Block, Picture, Tile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyKind {
    Text,
    Table,
    List,
    Chart,
    Form,
    Metrics,
    Dashboard,
    Image,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ArtifactBody {
    Text {
        markdown: String,
    },
    Table {
        columns: Vec<ArtifactColumn>,
        rows: Vec<Vec<Value>>,
    },
    List {
        items: Vec<ArtifactListItem>,
    },
    Chart {
        plot: Plot,
        x_label: Option<String>,
        y_label: Option<String>,
        series: Vec<Series>,
    },
    Form {
        fields: Vec<Field>,
        submit_label: Option<String>,
    },
    Metrics {
        tiles: Vec<Tile>,
    },
    Dashboard {
        blocks: Vec<Block>,
    },
    Image(Picture),
}

impl ArtifactBody {
    #[must_use]
    pub const fn kind(&self) -> BodyKind {
        match self {
            Self::Text { .. } => BodyKind::Text,
            Self::Table { .. } => BodyKind::Table,
            Self::List { .. } => BodyKind::List,
            Self::Chart { .. } => BodyKind::Chart,
            Self::Form { .. } => BodyKind::Form,
            Self::Metrics { .. } => BodyKind::Metrics,
            Self::Dashboard { .. } => BodyKind::Dashboard,
            Self::Image(_) => BodyKind::Image,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactColumn {
    pub key: String,
    pub heading: String,
    pub numeric: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactListItem {
    pub title: String,
    pub note: Option<String>,
    pub done: Option<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
    Bool(bool),
    Empty,
}

impl Value {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(text) => text.trim().is_empty(),
            Self::Number(_) | Self::Bool(_) => false,
        }
    }
}

// Why: the text form a filter matches and Copy writes; empty is blank.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => f.write_str(text),
            Self::Number(number) => write!(f, "{number}"),
            Self::Bool(on) => write!(f, "{on}"),
            Self::Empty => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Plot {
    Bar,
    Line,
    Pie,
}

#[derive(Debug, Clone, PartialEq)]
// Why: lint-ok: core-duplicate the section's chart series; ui-sections links no core models
pub struct Series {
    pub name: String,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq)]
// Why: lint-ok: core-duplicate the section's chart point; ui-sections links no core models
pub struct Point {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub key: String,
    pub label: String,
    pub control: FieldControl,
    pub required: bool,
    pub placeholder: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldControl {
    Text,
    Multiline,
    Number,
    Select { options: Vec<String> },
    Checkbox,
}
