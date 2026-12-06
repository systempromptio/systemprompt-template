//! What the Graph tab draws: the subjects core links, the controls above the
//! canvas and the subject opened beside it.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::graph::{FocusDepth, LayoutKind};

use super::model::FactRow;
use crate::transcript::RowRef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectNode {
    pub id: String,
    pub label: String,
    pub facts: u32,
    pub kinds: Vec<String>,
}

impl SubjectNode {
    #[must_use]
    pub fn kind(&self) -> Option<&str> {
        self.kinds.first().map(String::as_str)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectLink {
    pub from: String,
    pub to: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SubjectGraph {
    pub nodes: Vec<SubjectNode>,
    pub links: Vec<SubjectLink>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SubjectOpen {
    pub id: RowRef,
    pub label: String,
    pub facts: Load<Vec<FactRow>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphPicker {
    Kind,
    Topic,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphPanel {
    pub graph: Load<SubjectGraph>,
    pub depth: FocusDepth,
    pub layout: LayoutKind,
    pub kind: Option<String>,
    pub topic: Option<String>,
    pub open: Option<SubjectOpen>,
    pub picking: Option<GraphPicker>,
}

impl Default for GraphPanel {
    fn default() -> Self {
        Self {
            graph: Load::Idle,
            depth: FocusDepth::One,
            layout: LayoutKind::Clustered,
            kind: None,
            topic: None,
            open: None,
            picking: None,
        }
    }
}
