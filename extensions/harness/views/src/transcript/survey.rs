//! What one look at the session model tells the transcript: its revision, the
//! rows to show, the run status, the subagent sessions to follow and the parts
//! still alive.

use std::collections::HashSet;

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::{PartBody, PartId, SessionId};
use systemprompt_harness::client::screen::session_header::RunPhase;

use crate::state::session_model::SessionModel;
use crate::transcript::rows::{self, RowKey};
use crate::transcript::tool_info;

pub(super) struct Survey {
    pub(super) revision: u64,
    pub(super) rows: Vec<RowKey>,
    pub(super) status: RunStatus,
    pub(super) children: Vec<SessionId>,
    pub(super) live_parts: HashSet<PartId>,
}

pub(super) fn survey(model: &SessionModel) -> Survey {
    let messages = model.visible_messages();
    let mut children = Vec::new();
    let mut live_parts = HashSet::new();
    for part in messages.iter().flat_map(|entry| entry.parts.iter()) {
        live_parts.insert(part.id.clone());
        match &part.body {
            PartBody::Tool { tool, state, .. }
                if tool_info::ToolKind::of(tool) == tool_info::ToolKind::Task =>
            {
                children.extend(tool_info::child_session(state));
            },
            PartBody::Subtask {
                child_session: Some(child),
                ..
            } => children.push(child.clone()),
            _ => {},
        }
    }
    Survey {
        revision: model.revision,
        rows: rows::row_keys(messages, RunPhase::from(&model.status) != RunPhase::Idle),
        status: model.status.clone(),
        children,
        live_parts,
    }
}
