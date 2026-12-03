//! From a transcript's entries, one at a time as a host reads them, to its
//! lines: consecutive tool calls fold into one line, so every host groups
//! them the same way.

use super::model::{ArtifactCard, Line, PlanStep, ToolCall};

/// One entry of a transcript before tool calls are folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    Mine { text: String, at: Option<String> },
    Reply { text: String, complete: bool },
    Tool(ToolCall),
    Plan(Vec<PlanStep>),
    Artifact(ArtifactCard),
}

#[must_use]
pub fn fold(entries: impl IntoIterator<Item = Heard>) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for entry in entries {
        match entry {
            Heard::Mine { text, at } => lines.push(Line::Mine { text, at }),
            Heard::Reply { text, complete } => lines.push(Line::Reply { text, complete }),
            Heard::Tool(call) => match lines.last_mut() {
                Some(Line::Tools(calls)) => calls.push(call),
                _ => lines.push(Line::Tools(vec![call])),
            },
            Heard::Plan(steps) => lines.push(Line::Plan(steps)),
            Heard::Artifact(card) => lines.push(Line::Artifact(card)),
        }
    }
    lines
}
