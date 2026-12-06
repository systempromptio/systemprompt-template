//! The kept-artifact document format.
//!
//! A kept artifact is an HTML document holding its typed body as a JSON
//! island, a small page that draws the same body in a browser with no network
//! access, and the live-page manifest derived from its binding and actions.
//! The desktop, the phone and the MCP toolset share this crate; nothing here
//! reaches a file system or the network.

pub mod action;
pub mod binding;
pub mod body;
pub mod capabilities;
pub mod error;
pub mod html;
mod page;
mod page_css;
mod page_js;
pub mod path;
pub mod project;
pub mod source;
pub mod validate;

use serde::{Deserialize, Serialize};

pub use action::{Action, ActionRun};
pub use binding::{Binding, ColumnPick, Freshness, Projection, Refresh, TilePick};
pub use body::{
    Block, BlockSpan, Body, Cell, ChartKind, Column, FieldControl, FormField, ImageSource,
    ListItem, Point, Polarity, Series, Tile,
};
pub use capabilities::{Capabilities, ServerTools, capabilities, manifest};
pub use error::{Invalid, WireError};
pub use html::{decode_html, encode_html, island};
pub use page::page;
pub use path::{Path, Step};
pub use project::{Missing, Projected, project, project_binding};
pub use source::{data_of, data_owned, json_in_text};
pub use validate::validate;

pub const FORMAT: &str = "systemprompt.artifact/1";
pub const ISLAND_ID: &str = "sp-artifact";

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct KeptArtifact {
    pub format: String,
    pub title: String,
    pub body: Body,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<Binding>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<Provenance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refreshed_at: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub undeclared: bool,
}

impl KeptArtifact {
    pub fn new(title: impl Into<String>, body: Body) -> Self {
        Self {
            format: FORMAT.to_owned(),
            title: title.into(),
            body,
            binding: None,
            actions: Vec::new(),
            provenance: None,
            refreshed_at: None,
            undeclared: false,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub session_id: String,
    pub artifact_id: String,
    pub version: u32,
}
