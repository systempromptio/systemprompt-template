//! The open workbook's or deck's live session, carried over the client
//! calls the text document's uses (join, push, the live channel, presence,
//! leave, the timers and the offline probe), keyed by the document the desk
//! was opened for; and Present ended by the platform fed back to the deck.

use std::time::Duration;

use systemprompt_drive::client::CollabJoined;
use systemprompt_drive::collab::LiveReplica;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::editor::collab::{
    CollabEffect, CollabEvent, CollabJoinAnswer, CollabLiveSignal, CollabPushRefusal, RETRY_MS,
};
use systemprompt_ui_views::slides::{SlidesIntent, dispatch};

use super::super::super::{Effect, LiveApp};
use super::super::edit::{
    EditEffect, EditEvent, JoinRefusal, Leaving, PushFailure, carry, level, signal,
};
use super::super::sheet::{SheetSeat, clock};
use super::super::slides::DeckSeat;

enum Heard {
    Event(CollabEvent),
    Joined(Box<CollabJoined>),
}

fn opened(app: &LiveApp) -> Option<DocumentId> {
    let desks = &app.drive.ui.desks;
    if desks.sheet.is_none() && desks.deck.is_none() {
        return None;
    }
    desks.open.as_ref().map(|(id, _)| id.clone())
}

// Why: a desk's collab effect leaves as the same client call a text
// document's does, with the desk's session and replica version.
pub(super) fn send(app: &mut LiveApp, effect: CollabEffect) {
    let Some(id) = opened(app) else {
        return;
    };
    let desks = &app.drive.ui.desks;
    let copy = desks
        .sheet
        .as_ref()
        .map(super::super::sheet::SheetDesk::copy)
        .or_else(|| {
            desks
                .deck
                .as_ref()
                .map(super::super::slides::DeckDesk::copy)
        });
    let Some(copy) = copy else {
        return;
    };
    let leaving = Leaving {
        session: copy.session().session(),
        version: copy.replica().map(LiveReplica::version).unwrap_or_default(),
        now: clock(),
        generation: desks.generation,
    };
    if let Some(effect) = carry(&id, effect, leaving) {
        app.push(Effect::DriveEdit(effect));
    }
}

fn answer(joined: &CollabJoined) -> CollabJoinAnswer {
    CollabJoinAnswer {
        session: joined.session_id.clone(),
        seq: joined.seq,
        level: level(joined.level),
    }
}

fn step(app: &mut LiveApp, now: u64, heard: Heard) {
    let desks = &mut app.drive.ui.desks;
    if let Some(desk) = desks.sheet.as_mut() {
        let outs = match heard {
            Heard::Event(event) => desk.hear(now, event),
            Heard::Joined(j) => {
                let said = answer(&j);
                desk.joined(now, j.snapshot, j.peer_id, said)
            },
        };
        match outs {
            Ok(outs) => outs.into_iter().for_each(|o| app.sheet_out(o)),
            Err(error) => tracing::warn!(%error, "the workbook did not take the session's answer"),
        }
    } else if let Some(desk) = desks.deck.as_mut() {
        let outs = match heard {
            Heard::Event(event) => desk.hear(now, event),
            Heard::Joined(j) => {
                let said = answer(&j);
                desk.joined(now, j.snapshot, j.peer_id, said)
            },
        };
        match outs {
            Ok(outs) => outs.into_iter().for_each(|o| app.deck_out(o)),
            Err(error) => tracing::warn!(%error, "the deck did not take the session's answer"),
        }
    }
}

// Why: a call that could not reach the instance takes the session offline,
// and a probe after the retry wait asks whether it answers again.
fn offline(app: &mut LiveApp, id: DocumentId) {
    let now = clock();
    step(app, now, Heard::Event(CollabEvent::Online(false)));
    let generation = app.drive.ui.desks.generation;
    app.push(Effect::DriveEdit(EditEffect::Wake {
        id,
        at: now + RETRY_MS,
        after: Duration::from_millis(RETRY_MS),
        probe: true,
        generation,
    }));
}

pub(crate) fn on_event(app: &mut LiveApp, event: EditEvent) {
    let id = event.document().clone();
    if opened(app).as_ref() != Some(&id) {
        return;
    }
    // Why: a late answer to the desk opened before this one is not its own.
    if event
        .generation()
        .is_some_and(|g| g != app.drive.ui.desks.generation)
    {
        return;
    }
    let now = clock();
    let heard = match event {
        EditEvent::Joined { result: Ok(j), .. } => Heard::Joined(j),
        EditEvent::Joined {
            result: Err(why), ..
        } => Heard::Event(match why {
            JoinRefusal::Forbidden => CollabEvent::JoinForbidden,
            JoinRefusal::Failed => CollabEvent::JoinFailed,
            JoinRefusal::Unreachable => {
                offline(app, id);
                CollabEvent::JoinFailed
            },
        }),
        EditEvent::Pushed { result, .. } => Heard::Event(match result {
            Ok(applied) => CollabEvent::Pushed {
                seq: applied.seq,
                missing: applied.missing,
            },
            Err(PushFailure::Refused(why)) => CollabEvent::PushRefused(why),
            Err(PushFailure::Unreachable) => {
                offline(app, id);
                CollabEvent::PushRefused(CollabPushRefusal::Failed)
            },
        }),
        // Why: who else is here goes to the desk's roster, never the session.
        EditEvent::Live {
            event: Some(systemprompt_drive::client::CollabLiveEvent::Awareness(said)),
            ..
        } => {
            super::super::edit::desk_heard(app, *said);
            return;
        },
        EditEvent::Live { event: None, .. } => {
            Heard::Event(CollabEvent::Live(CollabLiveSignal::Dropped))
        },
        EditEvent::Live {
            event: Some(said), ..
        } => match signal(said) {
            Some(signal) => Heard::Event(CollabEvent::Live(signal)),
            None => return,
        },
        EditEvent::Left { .. } => return,
        EditEvent::Due { at, probe, .. } => {
            let event = if probe {
                CollabEvent::Online(true)
            } else {
                CollabEvent::Tick
            };
            step(app, now.max(at), Heard::Event(event));
            if !probe {
                super::super::edit::desk_due(app, id);
            }
            return;
        },
    };
    step(app, now, heard);
}

// Why: closing the desk leaves its session, which closes the live channel
// and lets core save what it holds.
pub(super) fn leave(app: &mut LiveApp) {
    if opened(app).is_some() {
        step(app, clock(), Heard::Event(CollabEvent::Leave));
    }
}

// Why: the platform ends Present on its own (Escape, or the window leaving
// full screen); the deck and the workspace hear it, so neither still says
// presenting.
pub(super) fn follow_present(app: &mut LiveApp) {
    if app.platform.present.is_some() {
        return;
    }
    app.drive.ui.workspace.presenting = false;
    let presenting = app
        .drive
        .ui
        .desks
        .deck
        .as_ref()
        .is_some_and(|d| d.state().presenting().is_some());
    if presenting {
        dispatch(app, &SlidesIntent::ExitPresent);
    }
}
