//! The engine's side of a session's edits: reading its changed files,
//! reverting and restoring, and renaming, each answered as an event.

use systemprompt_engine::store::{MessageId, SessionId};
use systemprompt_engine::workspace::FileDiff;

use super::super::Event;
use super::super::services::Services;

#[derive(Debug, Clone)]
pub enum EditsEffect {
    ReadChanges(SessionId),
    Revert { id: SessionId, message: MessageId },
    Unrevert(SessionId),
    Rename { id: SessionId, title: String },
}

/// Which edit an answer is for, so a failure is named for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKind {
    Revert,
    Unrevert,
    Rename,
}

#[derive(Debug, Clone)]
pub enum EditsEvent {
    Changes {
        id: SessionId,
        result: Result<Vec<FileDiff>, String>,
    },
    Done {
        id: SessionId,
        kind: EditKind,
        result: Result<(), String>,
    },
}

// Why: the store's write is blocking, so the rename runs off the runtime's
// threads; the change feed carries the new title to the list and the tab.
async fn rename(s: &Services, id: &SessionId, title: String) -> Result<(), String> {
    let store = s.engine.store().clone();
    let key = id.clone();
    let written = tokio::task::spawn_blocking(move || {
        store
            .set_title(&key, &title)
            .map(drop)
            .map_err(|e| e.to_string())
    })
    .await;
    written.unwrap_or_else(|e| Err(e.to_string()))
}

pub async fn run(s: &Services, effect: EditsEffect) -> Event {
    Event::Edits(match effect {
        EditsEffect::ReadChanges(id) => {
            let result = s.engine.diff(&id).await.map_err(|e| e.to_string());
            EditsEvent::Changes { id, result }
        },
        EditsEffect::Revert { id, message } => {
            let result = s
                .engine
                .revert(&id, &message)
                .await
                .map(drop)
                .map_err(|e| e.to_string());
            EditsEvent::Done {
                id,
                kind: EditKind::Revert,
                result,
            }
        },
        EditsEffect::Unrevert(id) => {
            let result = s
                .engine
                .unrevert(&id)
                .await
                .map(drop)
                .map_err(|e| e.to_string());
            EditsEvent::Done {
                id,
                kind: EditKind::Unrevert,
                result,
            }
        },
        EditsEffect::Rename { id, title } => {
            let result = rename(s, &id, title).await;
            EditsEvent::Done {
                id,
                kind: EditKind::Rename,
                result,
            }
        },
    })
}
