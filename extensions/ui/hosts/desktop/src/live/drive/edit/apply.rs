//! The session driven: one event in, its effects carried out on the
//! window's state, the client calls among them pushed for the runner.

use std::collections::VecDeque;

use systemprompt_drive::client::CollabJoinMode;
use systemprompt_drive::collab::LiveReplica;
use systemprompt_identifiers::DocumentEditSessionId;
use systemprompt_models::documents::{AwarenessMode, AwarenessState};
use systemprompt_ui_views::components::editor::{BlockEditor, SourceChange};
use systemprompt_ui_views::editor::LiveSource;
use systemprompt_ui_views::editor::collab::{
    CollabEffect, CollabEvent, CollabLiveSignal, CollabMode, PresenceMode,
};

use super::super::super::{Effect, LiveApp};
use super::live::Unsent;
use super::transport::{self, Leaving};
use super::{DocEdit, EDITOR_ID, EditEffect, chrome};

// Why: core names a caret's colour by tone; this reader's own is drawn by
// the others from their user id, as the avatar is.
const CARET_TONE: &str = "tone-person";

pub(super) const fn join_mode(mode: CollabMode) -> CollabJoinMode {
    match mode {
        CollabMode::Edit => CollabJoinMode::Edit,
        CollabMode::Comment => CollabJoinMode::Comment,
        CollabMode::View => CollabJoinMode::View,
    }
}

const fn presence(mode: PresenceMode) -> AwarenessMode {
    match mode {
        PresenceMode::Editing => AwarenessMode::Editing,
        PresenceMode::Commenting => AwarenessMode::Commenting,
        PresenceMode::Viewing => AwarenessMode::Viewing,
    }
}

pub(super) fn awareness(
    session: Option<&DocumentEditSessionId>,
    mode: PresenceMode,
) -> AwarenessState {
    AwarenessState {
        session_id: session.cloned(),
        color: CARET_TONE.to_owned(),
        mode: presence(mode),
        cursor: None,
        selection: Vec::new(),
        viewport: None,
        agent: None,
    }
}

// Why: every event the session takes goes through here, so the effects it
// asks for are carried out in order and the updates it still holds stay
// matched with the edits that made them.
pub(super) fn feed(app: &mut LiveApp, event: CollabEvent) {
    let locale = app.locale;
    let mut pending = VecDeque::from([event]);
    let mut out = Vec::new();
    while let Some(event) = pending.pop_front() {
        let edit = &mut app.drive.ui.edit;
        let Some(live) = edit.live.as_mut() else {
            return;
        };
        let now = live.now();
        for effect in live.session.apply(now, event) {
            act(edit, (effect, now), (&mut pending, &mut out));
        }
    }
    let edit = &mut app.drive.ui.edit;
    if let Some(live) = edit.live.as_mut() {
        while live.unsent.len() > live.session.waiting() {
            live.unsent.pop_front();
        }
        let editable = live.session.editable();
        if edit.editor.is_read_only() == editable {
            edit.editor.set_read_only(!editable);
        }
    }
    chrome::fill(edit, locale);
    for effect in out {
        app.push(Effect::DriveEdit(effect));
    }
}

fn act(
    edit: &mut DocEdit,
    (effect, now): (CollabEffect, u64),
    (pending, out): (&mut VecDeque<CollabEvent>, &mut Vec<EditEffect>),
) {
    let Some(live) = edit.live.as_mut() else {
        return;
    };
    match effect {
        CollabEffect::Import(update) => import(edit, &update, pending),
        CollabEffect::Reset { carry } => reset(edit, &carry, pending),
        other => {
            let version = live
                .source
                .as_ref()
                .map(|s| s.replica().version())
                .unwrap_or_default();
            let leaving = Leaving {
                session: live.session.session(),
                version,
                now,
                generation: live.generation,
            };
            out.extend(transport::carry(&live.id, other, leaving));
        },
    }
}

// Why: an update this replica cannot take (its dependencies are missing)
// asks for a fresh join, which brings them in the snapshot.
fn import(edit: &mut DocEdit, update: &[u8], pending: &mut VecDeque<CollabEvent>) {
    let Some(source) = edit.live.as_mut().and_then(|l| l.source.as_mut()) else {
        return;
    };
    match source.receive(update) {
        Ok(change) => edit.editor.refresh(&*source, &change),
        Err(error) => {
            tracing::warn!(%error, "a live update did not import; joining again");
            pending.push_back(CollabEvent::Live(CollabLiveSignal::Resync));
        },
    }
}

// Why: the replica opens again from the join's snapshot under the peer it
// assigned; the edits the session still held are made again on top, so
// they leave as this peer's own, in the order they were first made.
fn reset(edit: &mut DocEdit, carry: &[Vec<u8>], pending: &mut VecDeque<CollabEvent>) {
    let Some(live) = edit.live.as_mut() else {
        return;
    };
    let Some(joined) = live.joined.as_ref() else {
        return;
    };
    // Why: a snapshot that does not open leaves the session with nothing to
    // edit; it is dropped so the session waits and joins again.
    let replica = match LiveReplica::open(&joined.snapshot, joined.peer_id) {
        Ok(replica) => replica,
        Err(error) => {
            tracing::warn!(%error, "the joined snapshot did not open; joining again");
            pending.push_back(CollabEvent::Live(CollabLiveSignal::Dropped));
            return;
        },
    };
    let first = live.source.is_none();
    if let Some(source) = live.source.as_mut() {
        source.reopen(replica);
    } else {
        live.source = Some(LiveSource::new(replica));
    }
    let Some(source) = live.source.as_mut() else {
        return;
    };
    let held = std::mem::take(&mut live.unsent);
    for chunk in carry {
        let Some(again) = held.iter().find(|u| &u.update == chunk) else {
            tracing::warn!("a held update had no edits to make again; it is not carried");
            continue;
        };
        if let Err(error) = source.apply(&again.ops) {
            tracing::warn!(%error, "a held edit did not apply to the fresh replica");
            continue;
        }
        if let Ok(Some(update)) = source.take_update() {
            live.unsent.push_back(Unsent {
                update: update.clone(),
                ops: again.ops.clone(),
            });
            pending.push_back(CollabEvent::Local(update));
        }
    }
    if first {
        edit.editor = BlockEditor::open(EDITOR_ID, &*source, edit.editor.locale);
    } else {
        edit.editor.refresh(&*source, &SourceChange::Structure);
    }
}
