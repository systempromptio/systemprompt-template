//! The edit session's answers taken in, and its client calls carried out:
//! join, push, the live channel, presence, the caret, leave and the timer.

use std::sync::PoisonError;
use std::time::Duration;

use systemprompt_drive::client::DriveClient;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::editor::collab::{
    CollabEvent, CollabJoinAnswer, CollabLiveSignal, RETRY_MS,
};

use super::super::super::runner::ServiceLink;
use super::super::super::{Effect, Event, LiveApp};
use super::apply::feed;
use super::{EditEffect, EditEvent, JoinRefusal, PushFailure, SectionProblem, follow, leave, wire};

// Why: a call that could not reach the instance takes the session offline,
// and a probe after the retry wait asks whether it answers again.
fn offline(app: &mut LiveApp) {
    feed(app, CollabEvent::Online(false));
    let Some(live) = app.drive.ui.edit.live.as_mut() else {
        return;
    };
    let at = live.now() + RETRY_MS;
    let id = live.id.clone();
    app.push(Effect::DriveEdit(EditEffect::Wake {
        id,
        at,
        after: Duration::from_millis(RETRY_MS),
        probe: true,
    }));
}

fn joined(
    app: &mut LiveApp,
    result: Result<Box<systemprompt_drive::client::CollabJoined>, JoinRefusal>,
) {
    match result {
        Ok(answer) => {
            let event = CollabEvent::Joined(CollabJoinAnswer {
                session: answer.session_id.clone(),
                seq: answer.seq,
                level: wire::level(answer.level),
            });
            if let Some(live) = app.drive.ui.edit.live.as_mut() {
                live.joined = Some(answer);
            }
            feed(app, event);
        },
        Err(JoinRefusal::Forbidden) => feed(app, CollabEvent::JoinForbidden),
        Err(JoinRefusal::Failed) => feed(app, CollabEvent::JoinFailed),
        Err(JoinRefusal::Unreachable) => {
            offline(app);
            feed(app, CollabEvent::JoinFailed);
        },
    }
}

fn heard(app: &mut LiveApp, event: Option<systemprompt_drive::client::CollabLiveEvent>) {
    let Some(event) = event else {
        feed(app, CollabEvent::Live(CollabLiveSignal::Dropped));
        return;
    };
    if let systemprompt_drive::client::CollabLiveEvent::Awareness(said) = event {
        let Some(live) = app.drive.ui.edit.live.as_mut() else {
            return;
        };
        // Why: a document has one edit session, so every participant's
        // state names it; the channel relays this window's own state back
        // too, and the roster leaves this user out by their id.
        let now = live.now();
        let (key, state) = wire::peer(*said);
        live.roster.receive(now, key, state);
        super::super::port::presence(app);
        return;
    }
    if let Some(signal) = wire::signal(event) {
        feed(app, CollabEvent::Live(signal));
    }
}

pub fn on_event(app: &mut LiveApp, event: EditEvent) {
    if leave::heard(app, &event) {
        return;
    }
    if app
        .drive
        .ui
        .edit
        .live
        .as_ref()
        .is_none_or(|l| &l.id != event.document())
    {
        super::super::ui::desk_heard(app, event);
        return;
    }
    match event {
        EditEvent::Joined { result, .. } => joined(app, result),
        EditEvent::Pushed {
            result: Ok(applied),
            ..
        } => feed(
            app,
            CollabEvent::Pushed {
                seq: applied.seq,
                missing: applied.missing,
            },
        ),
        EditEvent::Pushed {
            result: Err(PushFailure::Refused(why)),
            ..
        } => feed(app, CollabEvent::PushRefused(why)),
        EditEvent::Pushed {
            result: Err(PushFailure::Unreachable),
            ..
        } => {
            offline(app);
            feed(
                app,
                CollabEvent::PushRefused(
                    systemprompt_ui_views::editor::collab::CollabPushRefusal::Failed,
                ),
            );
        },
        EditEvent::Live { event, .. } => heard(app, event),
        EditEvent::Left { .. } => {},
        EditEvent::Due { at, probe, .. } => {
            // Why: a person not heard from for the stale time leaves the
            // roster on the session's own clock, and the presence with them.
            let lapsed = app.drive.ui.edit.live.as_mut().is_some_and(|live| {
                live.reach(at);
                let now = live.clock();
                live.roster.expire(now)
            });
            if lapsed {
                super::super::port::presence(app);
            }
            if probe {
                feed(app, CollabEvent::Online(true));
            } else {
                feed(app, CollabEvent::Tick);
                follow::caret_due(app);
            }
        },
    }
}

fn client(link: &ServiceLink) -> Option<DriveClient> {
    link.services.person.client(&link.services.drive).ok()
}

// Why: the one live channel open per document, stopped when the session
// closes it; dropping the channel stops its reader.
fn open_live(link: &'static ServiceLink, id: DocumentId) {
    close_live(link, &id);
    let task_id = id.clone();
    let task = link.runtime.spawn(async move {
        let channel = client(link).map(|c| c.collab_live(&task_id));
        if let Some(Ok(mut channel)) = channel {
            while let Some(event) = channel.next().await {
                link.post(Event::DriveEdit(EditEvent::Live {
                    id: task_id.clone(),
                    event: Some(event),
                }));
            }
        }
        link.post(Event::DriveEdit(EditEvent::Live {
            id: task_id,
            event: None,
        }));
    });
    let mut open = link
        .services
        .held
        .channels
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    open.push((id, task));
}

fn close_live(link: &ServiceLink, id: &DocumentId) {
    let mut open = link
        .services
        .held
        .channels
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    open.retain(|(at, task)| {
        if at == id {
            task.abort();
        }
        at != id
    });
}

fn answer(
    link: &'static ServiceLink,
    job: impl Future<Output = Option<EditEvent>> + Send + 'static,
) {
    link.runtime.spawn(async move {
        if let Some(event) = job.await {
            link.post(Event::DriveEdit(event));
        }
    });
}

pub fn run(link: &'static ServiceLink, effect: EditEffect) {
    let drive = client(link);
    match effect {
        EditEffect::Join { id, mode } => answer(link, async move {
            let result = match drive {
                Some(c) => c
                    .collab_join(&id, mode)
                    .await
                    .map(Box::new)
                    .map_err(|e| wire::join_refusal(&e)),
                None => Err(JoinRefusal::Unreachable),
            };
            Some(EditEvent::Joined { id, result })
        }),
        EditEffect::Push {
            id,
            session,
            version,
            update,
        } => answer(link, async move {
            let result = match drive {
                Some(c) => c
                    .collab_push(&id, &session, Some(&version), &update)
                    .await
                    .map_err(|e| wire::push_failure(&e)),
                None => Err(PushFailure::Unreachable),
            };
            Some(EditEvent::Pushed { id, result })
        }),
        EditEffect::OpenLive(id) => open_live(link, id),
        EditEffect::CloseLive(id) => close_live(link, &id),
        EditEffect::Awareness { id, state } => answer(link, async move {
            if let Some(c) = drive
                && let Err(error) = c.collab_awareness(&id, &state).await
            {
                tracing::debug!(%error, "presence was not announced");
            }
            None
        }),
        EditEffect::Cursor {
            id,
            session,
            cursor,
        } => answer(link, async move {
            if let Some(c) = drive
                && let Err(error) = c.collab_cursor(&id, &session, &cursor).await
            {
                tracing::debug!(%error, "the caret was not posted");
            }
            None
        }),
        EditEffect::Leave { id, session } => answer(link, async move {
            let result = match drive {
                Some(c) => c
                    .collab_leave(&id, &session)
                    .await
                    .map(drop)
                    .map_err(|error| {
                        tracing::debug!(%error, "the edit session was not left cleanly");
                        wire::leave_problem(&error)
                    }),
                None => Err(SectionProblem::Unreachable),
            };
            Some(EditEvent::Left { id, result })
        }),
        EditEffect::Wake {
            id,
            at,
            after,
            probe,
        } => answer(link, async move {
            tokio::time::sleep(after).await;
            Some(EditEvent::Due { id, at, probe })
        }),
    }
}
