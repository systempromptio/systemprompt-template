//! A collab session's transport effects read as the Drive client calls the
//! runner carries, shared by the text document, the workbook and the deck.

use std::time::Duration;

use systemprompt_identifiers::{DocumentEditSessionId, DocumentId};
use systemprompt_ui_views::editor::collab::CollabEffect;

use super::EditEffect;
use super::apply::{awareness, join_mode};

pub(crate) struct Leaving<'a> {
    pub session: Option<&'a DocumentEditSessionId>,
    pub version: Vec<u8>,
    pub now: u64,
    pub generation: u64,
}

// Why: an import and a reset touch the replica, which the caller holds;
// they come back as `None`.
pub(crate) fn carry(id: &DocumentId, effect: CollabEffect, at: Leaving<'_>) -> Option<EditEffect> {
    let id = id.clone();
    Some(match effect {
        CollabEffect::Join(mode) => EditEffect::Join {
            id,
            mode: join_mode(mode),
            generation: at.generation,
        },
        CollabEffect::OpenLive => EditEffect::OpenLive(id),
        CollabEffect::CloseLive => EditEffect::CloseLive(id),
        CollabEffect::Push { session, update } => EditEffect::Push {
            id,
            session,
            version: at.version,
            update,
            generation: at.generation,
        },
        CollabEffect::Announce(mode) => EditEffect::Awareness {
            state: awareness(at.session, mode),
            id,
        },
        CollabEffect::Leave(session) => EditEffect::Leave { id, session },
        CollabEffect::Wake(due) => EditEffect::Wake {
            id,
            at: due,
            after: Duration::from_millis(due.saturating_sub(at.now)),
            probe: false,
            generation: at.generation,
        },
        CollabEffect::Import(_) | CollabEffect::Reset { .. } => return None,
    })
}
