//! One paired session in the remote pages' groups: each turn's prose,
//! reasoning, tool groups, questions and permissions, and what still waits
//! on the person.

use chrono::{DateTime, Utc};
use systemprompt_identifiers::engine::{PermissionId, QuestionId};
use systemprompt_mobile::{
    PairedBlock, PairedQuestion, PairedQuestionStatus, PairedSession, PairedTool, PairedToolStatus,
    PairedTurn, PairedTurnStatus,
};

use super::session_row;
use crate::state::remote::{
    RemoteBlock, RemoteOption, RemotePermission, RemoteQuestion, RemoteQuestionItem, RemoteSession,
    RemoteTool, RemoteToolStatus, RemoteTurn, RemoteTurnStatus,
};

pub(super) fn session(open: &PairedSession, now: DateTime<Utc>) -> Option<RemoteSession> {
    let mut questions = Vec::new();
    let mut permissions = Vec::new();
    for need in open.needs.iter().map(block) {
        match need {
            RemoteBlock::Question(question) => questions.push(question),
            RemoteBlock::Permission(permission) => permissions.push(permission),
            _ => {},
        }
    }
    Some(RemoteSession {
        row: session_row(&open.row, now)?,
        turns: open.turns.iter().map(turn).collect(),
        questions,
        permissions,
    })
}

fn turn(t: &PairedTurn) -> RemoteTurn {
    RemoteTurn {
        id: t.id.clone(),
        user: t.user.as_ref().map(|prompt| prompt.text.clone()),
        blocks: t.blocks.iter().map(block).collect(),
        status: match t.status {
            PairedTurnStatus::Running => RemoteTurnStatus::Running,
            PairedTurnStatus::Done => RemoteTurnStatus::Done,
            PairedTurnStatus::Error => RemoteTurnStatus::Error,
            PairedTurnStatus::Interrupted => RemoteTurnStatus::Interrupted,
        },
    }
}

fn tool(t: &PairedTool) -> RemoteTool {
    RemoteTool {
        name: t.name.clone(),
        label: t.label.clone(),
        status: match t.status {
            PairedToolStatus::Running => RemoteToolStatus::Running,
            PairedToolStatus::Done => RemoteToolStatus::Done,
            PairedToolStatus::Error => RemoteToolStatus::Error,
        },
    }
}

fn item(q: &PairedQuestion) -> RemoteQuestionItem {
    RemoteQuestionItem {
        header: q.header.clone(),
        question: q.question.clone(),
        options: q
            .options
            .iter()
            .map(|o| RemoteOption {
                label: o.label.clone(),
                description: o.description.clone(),
            })
            .collect(),
        multiple: q.multiple,
    }
}

// Why: a question answers by its form's id; one without a form cannot be
// answered from the phone and is shown by its text alone.
fn question(
    form_id: Option<&String>,
    status: PairedQuestionStatus,
    questions: &[PairedQuestion],
) -> RemoteBlock {
    let Some(id) = form_id.and_then(|id| QuestionId::parse(id).ok()) else {
        return RemoteBlock::Other(
            questions
                .iter()
                .map(|q| q.question.as_str())
                .collect::<Vec<_>>()
                .join(" "),
        );
    };
    RemoteBlock::Question(RemoteQuestion {
        id,
        items: questions.iter().map(item).collect(),
        pending: status == PairedQuestionStatus::Pending,
    })
}

// Why: the blocks the remote pages have no group for (a change summary,
// a subagent, todos, a compaction) are drawn as one line of what they hold.
fn other(b: &PairedBlock) -> RemoteBlock {
    let label = match b {
        PairedBlock::DiffSummary { files, .. } => files
            .iter()
            .map(|f| f.file.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        PairedBlock::Subagent { description, .. } => description.clone(),
        PairedBlock::Todos { items, .. } => items
            .iter()
            .map(|t| t.content.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        PairedBlock::Compaction { summary, .. } => summary.clone().unwrap_or_default(),
        PairedBlock::Unknown { label } => label.clone(),
        _ => String::new(),
    };
    RemoteBlock::Other(label)
}

fn block(b: &PairedBlock) -> RemoteBlock {
    match b {
        PairedBlock::Text { text, streaming } => RemoteBlock::Text {
            text: text.clone(),
            streaming: *streaming,
        },
        PairedBlock::Reasoning {
            text,
            running,
            duration_ms,
        } => RemoteBlock::Reasoning {
            text: text.clone(),
            running: *running,
            seconds: duration_ms.and_then(|ms| u32::try_from(ms / 1000).ok()),
        },
        PairedBlock::ToolGroup {
            tools,
            running,
            failed,
        } => RemoteBlock::Tools {
            tools: tools.iter().map(tool).collect(),
            running: *running,
            failed: *failed,
        },
        PairedBlock::Question {
            form_id,
            status,
            questions,
            ..
        } => question(form_id.as_ref(), *status, questions),
        PairedBlock::Permission {
            id,
            action,
            resources,
            message,
            ..
        } => PermissionId::parse(id).map_or_else(
            |_| RemoteBlock::Other(action.clone()),
            |id| {
                RemoteBlock::Permission(RemotePermission {
                    id,
                    action: action.clone(),
                    resources: resources.clone(),
                    message: message.clone(),
                })
            },
        ),
        PairedBlock::Error { message, .. } | PairedBlock::Retry { message, .. } => {
            RemoteBlock::Error(message.clone())
        },
        other_block => other(other_block),
    }
}
