//! What a caller adds beside the model: edge names, the legend, which hubs
//! fold, group names and the layout to use.

use std::collections::{BTreeMap, BTreeSet};

use super::EdgeStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LayoutKind {
    #[default]
    Radial,
    Clustered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FocusDepth {
    #[default]
    One,
    Two,
}

impl FocusDepth {
    #[must_use]
    pub const fn hops(self) -> usize {
        match self {
            Self::One => 1,
            Self::Two => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LegendMark {
    Tone(u16),
    Edge(EdgeStyle),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LegendEntry {
    pub mark: LegendMark,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GraphExtras {
    pub edge_labels: BTreeMap<(String, String), String>,
    pub legend: Vec<LegendEntry>,
    pub collapsible: BTreeSet<String>,
    pub group_names: BTreeMap<usize, String>,
    pub layout: LayoutKind,
}

impl GraphExtras {
    #[must_use]
    pub fn edge_label(&self, from: &str, to: &str) -> Option<&str> {
        let key = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        self.edge_labels
            .get(&key(from, to))
            .or_else(|| self.edge_labels.get(&key(to, from)))
            .map(String::as_str)
    }

    #[must_use]
    pub fn label_edge(mut self, from: &str, to: &str, label: impl Into<String>) -> Self {
        self.edge_labels
            .insert((from.to_owned(), to.to_owned()), label.into());
        self
    }

    #[must_use]
    pub fn tone(mut self, tone: usize, label: impl Into<String>) -> Self {
        self.legend.push(LegendEntry {
            mark: LegendMark::Tone(u16::try_from(tone).unwrap_or(u16::MAX)),
            label: label.into(),
        });
        self
    }

    #[must_use]
    pub fn edge_style(mut self, style: EdgeStyle, label: impl Into<String>) -> Self {
        self.legend.push(LegendEntry {
            mark: LegendMark::Edge(style),
            label: label.into(),
        });
        self
    }

    #[must_use]
    pub fn collapsible(mut self, id: impl Into<String>) -> Self {
        self.collapsible.insert(id.into());
        self
    }

    #[must_use]
    pub fn group_name(mut self, group: usize, name: impl Into<String>) -> Self {
        self.group_names.insert(group, name.into());
        self
    }

    #[must_use]
    pub const fn layout(mut self, kind: LayoutKind) -> Self {
        self.layout = kind;
        self
    }
}
