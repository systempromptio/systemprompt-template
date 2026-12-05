//! A kept artifact's binding to a data source: one MCP tool, its input, the
//! projection of its result onto the body, and how fresh the data must be.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::body::{ChartKind, Polarity};
use crate::path::Path;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub server: String,
    pub tool: String,
    // JSON: an MCP tool's arguments, shaped by the tool's own input schema.
    #[serde(default)]
    pub input: Value,
    pub projection: Projection,
    #[serde(default)]
    pub freshness: Freshness,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "into", rename_all = "snake_case")]
pub enum Projection {
    Text {
        path: Path,
    },
    Table {
        rows: Path,
        columns: Vec<ColumnPick>,
    },
    List {
        items: Path,
        title: Path,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        detail: Option<Path>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        done: Option<Path>,
    },
    Metrics {
        tiles: Vec<TilePick>,
    },
    Chart {
        kind: ChartKind,
        points: Path,
        label: Path,
        value: Path,
        series: String,
    },
}

impl Projection {
    pub const fn target(&self) -> &'static str {
        match self {
            Self::Text { .. } => "text",
            Self::Table { .. } => "table",
            Self::List { .. } => "list",
            Self::Metrics { .. } => "metrics",
            Self::Chart { .. } => "chart",
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ColumnPick {
    pub key: String,
    pub label: String,
    pub path: Path,
    #[serde(default)]
    pub numeric: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TilePick {
    pub label: String,
    pub value: Path,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<Path>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good_when: Option<Polarity>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(deny_unknown_fields)]
pub struct Freshness {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_age_seconds: Option<u32>,
    #[serde(default)]
    pub refresh: Refresh,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Refresh {
    #[default]
    Manual,
    OnOpen,
}
