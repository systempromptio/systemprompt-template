//! The working pane's own model of an artifact, in the shapes of core's
//! artifact store (systemprompt-screens' `store::artifact`), so the host can
//! convert one into the other field by field. Times and the session stay
//! with the host; the view needs the id, title, version and body.

use systemprompt_artifact_wire::{Column, ListItem};
use systemprompt_identifiers::ArtifactId;
pub use systemprompt_models::session::{Point, Series};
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
        columns: Vec<Column>,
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

/// One table cell, or one form value.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Bool(bool),
    Empty,
}

/// Which chart draws a series.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChartKind {
    Bar,
    Line,
    Pie,
}

/// One form field.
#[derive(Debug, Clone, PartialEq, Eq)]
// Why: lint-ok: core-duplicate the pane's form field, Eq and its own FieldKind, not core's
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
// Why: lint-ok: core-duplicate a pane submission over the pane's own Cell, not core's
pub struct FormSubmission {
    pub artifact_id: ArtifactId,
    pub version: u32,
    pub values: Vec<FormValue>,
}

/// One field's typed value.
#[derive(Debug, Clone, PartialEq)]
// Why: lint-ok: core-duplicate one pane form value over the pane's own Cell, not core's
pub struct FormValue {
    pub key: String,
    pub value: Cell,
}
