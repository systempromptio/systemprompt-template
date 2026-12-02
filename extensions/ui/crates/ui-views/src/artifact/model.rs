//! The working pane's own model of an artifact, in the shapes of core's
//! artifact store (systemprompt-screens' `store::artifact`), so the host can
//! convert one into the other field by field. Times and the session stay
//! with the host; the view needs the id, title, version and body.

use systemprompt_identifiers::ArtifactId;
use systemprompt_ui_components::locale::Locale;

/// An artifact as the working pane draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct ArtifactView {
    pub id: String,
    pub title: String,
    pub version: u32,
    pub body: ArtifactBody,
    pub locale: Locale,
}

/// What an artifact holds, one shape per kind.
#[derive(Debug, Clone, PartialEq)]
pub enum ArtifactBody {
    Text {
        markdown: String,
    },
    Table {
        columns: Vec<TableColumn>,
        rows: Vec<Vec<Cell>>,
    },
    List {
        items: Vec<ListItem>,
    },
    Chart {
        kind: ChartKind,
        x_label: Option<String>,
        y_label: Option<String>,
        series: Vec<Series>,
    },
    Form {
        fields: Vec<FormField>,
        submit_label: Option<String>,
    },
}

/// Which shape an artifact's body has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtifactKind {
    Text,
    Table,
    List,
    Chart,
    Form,
}

impl ArtifactKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Table => "table",
            Self::List => "list",
            Self::Chart => "chart",
            Self::Form => "form",
        }
    }
}

impl ArtifactBody {
    #[must_use]
    pub const fn kind(&self) -> ArtifactKind {
        match self {
            Self::Text { .. } => ArtifactKind::Text,
            Self::Table { .. } => ArtifactKind::Table,
            Self::List { .. } => ArtifactKind::List,
            Self::Chart { .. } => ArtifactKind::Chart,
            Self::Form { .. } => ArtifactKind::Form,
        }
    }
}

/// A table column: its key, heading and whether it holds figures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub numeric: bool,
}

/// One table cell, or one form value.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Bool(bool),
    Empty,
}

/// One list item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub title: String,
    pub detail: Option<String>,
    pub done: Option<bool>,
}

/// Which chart draws a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChartKind {
    Bar,
    Line,
    Pie,
}

/// A named series.
#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub name: String,
    pub points: Vec<Point>,
}

/// One labelled value.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub label: String,
    pub value: f64,
}

/// One form field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub key: String,
    pub label: String,
    pub kind: FieldKind,
    pub required: bool,
    pub placeholder: Option<String>,
}

/// A form field's control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    Multiline,
    Number,
    Select { options: Vec<String> },
    Checkbox,
}

/// A filled-in form, sent back to the agent at the version it answers.
#[derive(Debug, Clone, PartialEq)]
pub struct FormSubmission {
    pub artifact_id: ArtifactId,
    pub version: u32,
    pub values: Vec<FormValue>,
}

/// One field's typed value.
#[derive(Debug, Clone, PartialEq)]
pub struct FormValue {
    pub key: String,
    pub value: Cell,
}
