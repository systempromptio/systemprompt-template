//! The version of the transcript's rows: a hash of every key and of what each
//! row shows under its key, so the virtual list rebuilds a row whose content
//! moved while its key stood still.
//!
//! The virtual list keeps a built row for as long as the list's version and
//! the row's key are unchanged. A key alone is not enough: a tool call keeps
//! its part's id from pending to done and a reply grows under one id, so a
//! row whose key is stable but whose content changed would stay drawn as it
//! was. Hashing the content into the version is what makes the list rebuild
//! it.

use std::collections::BTreeSet;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use systemprompt_models::session::transcript::{Outcome, Phase};

use super::{Row, RowKind, ToolRow};

pub(super) fn of(rows: &[Row], held: &BTreeSet<String>) -> u64 {
    let mut hasher = DefaultHasher::new();
    for row in rows {
        row.key.hash(&mut hasher);
        shown(&row.kind, &mut hasher);
    }
    // Why: a waiting line on a call's row changes that row's height, so
    // the version moves with the held set as well as with the keys.
    for call in held {
        call.hash(&mut hasher);
    }
    hasher.finish()
}

// Why: a tool row keeps its part's id from pending to running to done and a
// reply's text grows under one id, so the key alone says nothing of what the
// row draws; lengths stand for text, which only ever grows or is replaced.
fn shown(kind: &RowKind, hasher: &mut DefaultHasher) {
    match kind {
        RowKind::Tool(call) => tool(call, hasher),
        RowKind::Assistant {
            text,
            streaming,
            agent,
            ..
        } => (text.len(), streaming, agent).hash(hasher),
        RowKind::Reasoning {
            text, streaming, ..
        } => (text.len(), streaming).hash(hasher),
        RowKind::User { text, files, .. } => (text.len(), files.len()).hash(hasher),
        RowKind::Usage { figures, .. } => (
            figures.first_ms,
            figures.took_ms,
            figures.input,
            figures.cached,
            figures.output,
        )
            .hash(hasher),
        RowKind::Day { days_ago } => days_ago.hash(hasher),
        RowKind::Earlier { more } => more.hash(hasher),
        RowKind::Artifact { version, title, .. } => (version, title.len()).hash(hasher),
        RowKind::Approval { .. }
        | RowKind::Held { .. }
        | RowKind::Compacted
        | RowKind::Error { .. } => {},
    }
}

fn tool(call: &ToolRow, hasher: &mut DefaultHasher) {
    let summary = &call.summary;
    phase(&summary.phase).hash(hasher);
    (
        &summary.title,
        &summary.subject,
        summary.duration_ms,
        &call.server,
        call.exit,
        call.output.as_ref().map(String::len),
        call.diff.as_ref().map(String::len),
        call.input.len(),
        call.todos.len(),
    )
        .hash(hasher);
}

fn phase(phase: &Phase) -> (u8, usize) {
    match phase {
        Phase::Pending => (0, 0),
        Phase::Running => (1, 0),
        Phase::Done => (2, 0),
        Phase::Failed(outcome) => match outcome {
            Outcome::PolicyDenied(why) | Outcome::RuleDenied(why) | Outcome::Error(why) => {
                (3, why.len())
            },
            Outcome::Rejected(feedback) => (4, feedback.as_ref().map_or(0, String::len)),
            Outcome::Aborted => (5, 0),
        },
    }
}
