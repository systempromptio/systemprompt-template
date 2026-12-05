//! Serving one paired phone over its line: the streams it opens, the
//! requests it sends and the events it follows.
//!
//! The reader opens each channel message, hands what the session queued
//! back to the socket and acts on the stream events. A request runs as its
//! own task, so a slow prompt holds nothing else up; the answer, the events
//! it causes and the follower's events go out under the held's lock, in the
//! order the session seals them.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;

use systemprompt::engine::run::EngineEvent;
use systemprompt::remote_protocol::desktop::LineId;
use systemprompt::remote_protocol::error::RemoteResult;
use systemprompt::remote_protocol::mux::MuxEvent;
use systemprompt::traits::OwnedTask;
use tokio::sync::broadcast::error::RecvError;

use super::access::{StreamRoute, route};
use super::follow::{of_change, of_engine};
use super::peers::{LinkState, MAX_BODY, PhoneLink};
use super::reply::{JSON, NDJSON, NOT_FOUND, OK, TOO_LARGE, headers, push, reply};
use super::shared::now_ms;
use super::tunnel::LineCtx;
use super::turns::TurnTracker;
use super::wire::{DeskAnswer, DeskEvent, DeskRefusal, PhoneOp};

enum Pending {
    Ask { stream: u32, body: Vec<u8> },
    Page { stream: u32, route: StreamRoute },
    Follow,
}

fn opened(state: &mut LinkState, stream: u32, routed: Result<StreamRoute, u16>) -> Option<Pending> {
    match routed {
        Err(status) => {
            reply(state, stream, status, JSON, b"{}");
            None
        },
        Ok(StreamRoute::Ask) => {
            state.bodies.insert(stream, Vec::new());
            None
        },
        Ok(StreamRoute::Events) => {
            if let Err(error) = state.peer.mux_mut().respond(stream, OK, headers(NDJSON)) {
                tracing::debug!(stream, %error, "a phone's event stream closed at once");
                return None;
            }
            state.events = Some(stream);
            Some(Pending::Follow)
        },
        Ok(page @ StreamRoute::Page { .. }) => Some(Pending::Page {
            stream,
            route: page,
        }),
    }
}

fn on_event(state: &mut LinkState, event: MuxEvent) -> Option<Pending> {
    match event {
        MuxEvent::Opened { stream, request } => opened(state, stream, route(&request)),
        MuxEvent::Data { stream, chunk } => {
            state.peer.mux_mut().consumed(stream, chunk.cost);
            let body = state.bodies.get_mut(&stream)?;
            if body.len() + chunk.payload.len() > MAX_BODY {
                state.bodies.remove(&stream);
                reply(state, stream, TOO_LARGE, JSON, b"{}");
                return None;
            }
            body.extend_from_slice(&chunk.payload);
            None
        },
        MuxEvent::Finished { stream } => {
            let body = state.bodies.remove(&stream)?;
            Some(Pending::Ask { stream, body })
        },
        MuxEvent::Credit { stream } => {
            state.drain(stream);
            None
        },
        MuxEvent::Failed { stream, .. } => {
            state.forget_stream(stream);
            None
        },
        MuxEvent::Head { .. } => None,
    }
}

fn deliver(
    ctx: &LineCtx,
    held: &PhoneLink,
    line: LineId,
    ciphertext: &[u8],
) -> RemoteResult<Vec<Pending>> {
    let now = now_ms();
    let mut state = held.state();
    let sealed = state.peer.deliver(ciphertext, now)?;
    ctx.lines.send_sealed(line, sealed)?;
    let mut pending = Vec::new();
    while let Some(event) = state.peer.mux_mut().poll_event() {
        pending.extend(on_event(&mut state, event));
    }
    if ctx.lines.with_router(|router| router.is_idle(line)) {
        let acks = state.peer.ack_if_due(now)?;
        ctx.lines.send_sealed(line, acks)?;
    }
    state.flush(&ctx.lines, now)?;
    drop(state);
    Ok(pending)
}

pub(super) async fn serve_line(ctx: &LineCtx, held: &Arc<PhoneLink>, line: LineId) {
    loop {
        let ciphertext = match ctx.lines.next_message(line).await {
            Ok(ciphertext) => ciphertext,
            Err(error) => {
                tracing::debug!(%error, "a phone's line ended");
                return;
            },
        };
        match deliver(ctx, held, line, &ciphertext) {
            Ok(pending) => {
                for work in pending {
                    start(ctx, held, work);
                }
            },
            Err(error) => {
                tracing::info!(%error, "a phone's channel failed");
                return;
            },
        }
    }
}

fn start(ctx: &LineCtx, held: &Arc<PhoneLink>, work: Pending) {
    let (ctx, held) = (ctx.clone(), Arc::clone(held));
    match work {
        Pending::Ask { stream, body } => {
            let tasks = Arc::clone(&ctx.tasks);
            tasks.spawn("remote phone request", async move {
                answer(&ctx, &held, stream, &body).await;
            });
        },
        Pending::Page { stream, route } => page(&ctx, &held, stream, &route),
        Pending::Follow => {
            let snapshot = ctx.ops.snapshot();
            finish(&ctx, &held, |state| push(state, &snapshot));
            if !held.is_followed() {
                let task = OwnedTask::spawn("remote phone follow", follow(ctx, Arc::clone(&held)));
                held.follow(Some(task));
            }
        },
    }
}

// Why: a follower outlives the tunnel it started on; it writes to whichever
// socket is live.
fn finish(ctx: &LineCtx, held: &PhoneLink, write: impl FnOnce(&mut LinkState)) {
    let lines = ctx.shared.live();
    let mut state = held.state();
    write(&mut state);
    if let Some(lines) = lines
        && let Err(error) = state.flush(&lines, now_ms())
    {
        tracing::debug!(%error, "a phone's answer could not be sent");
    }
}

fn page(ctx: &LineCtx, held: &PhoneLink, stream: u32, route: &StreamRoute) {
    let StreamRoute::Page {
        session_id,
        before,
        limit,
    } = route
    else {
        return;
    };
    let found = ctx.ops.page(session_id, before.clone(), *limit);
    finish(ctx, held, |state| match found {
        Some(_) if state.withheld.contains(session_id) => {
            reply(state, stream, NOT_FOUND, JSON, b"{}");
        },
        Some(page) => {
            // Why: discard-ok: a derived record of derived records always serialises.
            let body = serde_json::to_vec(&page).unwrap_or_default();
            reply(state, stream, OK, JSON, &body);
        },
        None => reply(state, stream, NOT_FOUND, JSON, b"{}"),
    });
}

async fn answer(ctx: &LineCtx, held: &PhoneLink, stream: u32, body: &[u8]) {
    let (verdict, events, open) = match serde_json::from_slice::<PhoneOp>(body) {
        Err(error) => {
            tracing::debug!(%error, "a phone sent a request this desktop does not know");
            let refused = DeskAnswer::Refused {
                reason: DeskRefusal::UnknownRequest,
            };
            (refused, Vec::new(), None)
        },
        Ok(op)
            if op
                .session_id()
                .is_some_and(|session| held.state().withheld.contains(session)) =>
        {
            let refused = DeskAnswer::Refused {
                reason: DeskRefusal::NotAllowed,
            };
            (refused, Vec::new(), None)
        },
        Ok(op) => {
            let verdict = ctx.ops.act(&op).await;
            match (&op, verdict) {
                (PhoneOp::Sync, DeskAnswer::Done) => (verdict, ctx.ops.snapshot(), None),
                (PhoneOp::Open { session_id }, DeskAnswer::Done) => (
                    verdict,
                    ctx.ops.opened(session_id),
                    Some(session_id.clone()),
                ),
                _ => (verdict, Vec::new(), None),
            }
        },
    };
    // Why: discard-ok: a derived enum always serialises.
    let bytes = serde_json::to_vec(&verdict).unwrap_or_default();
    finish(ctx, held, |state| {
        if let Some(session) = open {
            state
                .since
                .entry(session.clone())
                .or_insert_with(|| now_ms().cast_signed());
            state.opened.insert(session);
        }
        push(state, &events);
        reply(state, stream, OK, JSON, &bytes);
    });
    ctx.shared.touch();
}

async fn follow(ctx: LineCtx, held: Arc<PhoneLink>) {
    let mut changes = ctx.ops.engine.store().subscribe();
    let mut events = ctx.ops.engine.subscribe();
    let mut turns = TurnTracker::default();
    loop {
        let lagged = tokio::select! {
            change = changes.recv() => match change {
                Ok(change) => {
                    turns.observe(&change);
                    finish(&ctx, &held, |state| {
                        let event = of_change(&change, &state.opened);
                        push(state, event.as_slice());
                    });
                    false
                },
                Err(RecvError::Lagged(_)) => true,
                Err(RecvError::Closed) => return,
            },
            event = events.recv() => match event {
                Ok(event) => {
                    if let EngineEvent::Status { session, .. } = &event
                        && held.state().since.contains_key(session)
                    {
                        ctx.shared.touch();
                    }
                    let mut out: Vec<DeskEvent> = of_engine(&event).into_iter().collect();
                    out.extend(turns.on_engine(&event, chrono::Utc::now().timestamp_millis()));
                    finish(&ctx, &held, |state| push(state, &out));
                    false
                },
                Err(RecvError::Lagged(_)) => true,
                Err(RecvError::Closed) => return,
            },
        };
        if lagged {
            tracing::info!("a phone's follow lagged; it is sent the desktop again");
            let snapshot = ctx.ops.snapshot();
            finish(&ctx, &held, |state| push(state, &snapshot));
        }
        if held.state().events.is_none() {
            return;
        }
    }
}
