//! The desktop's end of the relay: one socket, every phone's channels.
//!
//! Each relay message is routed by [`DesktopRouter`]. A channel's first
//! message opens a line and a handshake: XX for a pairing, IK for a paired
//! phone, refused after 30 seconds without completing. An authenticated line
//! replaces the phone's live one; a newer session of a phone closes the
//! older, and a reconnect with the session's id resumes it while it is
//! within its resume window. Presence from the relay marks phones online.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;
use std::time::Duration;

use systemprompt::identifiers::AccountId;
use systemprompt::remote_protocol::RemoteProtocol;
use systemprompt::remote_protocol::desktop::{
    DesktopRouter, DesktopWire, LineId, Routed, RouterLimits,
};
use systemprompt::remote_protocol::error::{RemoteError, RemoteResult};
use systemprompt::remote_protocol::keys::{KeyPair, PublicKey};
use systemprompt::remote_protocol::peer::Peer;
use systemprompt::remote_protocol::session::{Accepted, SessionOptions, Wire, accept};
use systemprompt::traits::CancellationToken;

use super::desk::DeskOps;
use super::history::DeskConnectionEnd;
use super::ledger::DeskAuditEvent;
use super::lines::TunnelLines;
use super::peers::PhoneLink;
use super::policy::TunnelPolicy;
use super::relay::{RelayFrame, RelaySocket};
use super::serve::serve_line;
use super::shared::{DeskShared, now_ms};
use crate::task_set::TaskSet;

pub(super) const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);
const SWEEP_EVERY: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub(super) struct LineCtx {
    pub(super) lines: Arc<TunnelLines>,
    pub(super) ops: DeskOps,
    pub(super) tasks: Arc<TaskSet>,
    pub(super) shared: Arc<DeskShared>,
    pub(super) key: KeyPair,
    pub(super) protocol: RemoteProtocol,
    pub(super) account: AccountId,
}

async fn handshake(ctx: &LineCtx, line: LineId) -> RemoteResult<Accepted> {
    let policy = TunnelPolicy { ctx };
    let mut wire = DesktopWire::new(&*ctx.lines, line);
    let first = wire.receive().await?;
    accept(
        &mut wire,
        &first,
        &ctx.key,
        &policy,
        SessionOptions::default(),
    )
    .await
}

fn paired(ctx: &LineCtx, phone: &PublicKey) {
    if let Some(ledger) = ctx.shared.ledger.get()
        && let Err(error) = ledger.add(&ctx.account, phone, now_ms().cast_signed())
    {
        tracing::warn!(%error, "a paired phone could not be kept");
    }
    ctx.shared.hide();
    ctx.shared
        .audit(phone.fingerprint(), DeskAuditEvent::Paired);
}

fn label(ctx: &LineCtx, phone: &PublicKey) -> String {
    ctx.shared
        .ledger
        .get()
        .and_then(|ledger| ledger.find(&ctx.account, phone))
        .map_or_else(|| phone.fingerprint(), |stored| stored.label())
}

// Why: a newer session of the same phone closes the older one.
fn install(ctx: &LineCtx, held: &Arc<PhoneLink>) {
    if let Some(older) = ctx.shared.book.insert(Arc::clone(held))
        && !Arc::ptr_eq(&older, held)
    {
        ctx.shared
            .end(&older, Some(&ctx.lines), DeskConnectionEnd::Replaced);
    }
}

fn attached(
    ctx: &LineCtx,
    accepted: Accepted,
    line: LineId,
) -> RemoteResult<(Arc<PhoneLink>, u64)> {
    let switched = ctx.lines.with_router(|router| router.authenticated(line));
    ctx.lines.wake(&switched.moot);
    ctx.lines
        .wake(&switched.replaced.into_iter().collect::<Vec<_>>());
    let now = now_ms();
    match accepted {
        Accepted::Paired { session, phone } => {
            let mut peer = Peer::new(session, false);
            peer.mux_mut().serve(true);
            let held = Arc::new(PhoneLink::new(phone, peer, line));
            let generation = held.state().generation;
            paired(ctx, &phone);
            install(ctx, &held);
            Ok((held, generation))
        },
        Accepted::Reconnected(established) => {
            let phone = established.remote_static;
            let resumed = established.resumed;
            let current = ctx.shared.book.get(&phone.peer_id()).filter(|_| resumed);
            let held = current.unwrap_or_else(|| {
                let mut peer = Peer::new(established.new_session(SessionOptions::default()), false);
                peer.mux_mut().serve(true);
                let fresh = Arc::new(PhoneLink::new(phone, peer, line));
                install(ctx, &fresh);
                ctx.shared
                    .audit(label(ctx, &phone), DeskAuditEvent::Connected);
                fresh
            });
            let mut state = held.state();
            let (generation, sealed) = state.peer.attach(established, now)?;
            state.line = Some(line);
            state.generation = generation;
            state.detached_at = None;
            ctx.lines.send_sealed(line, sealed)?;
            drop(state);
            Ok((held, generation))
        },
    }
}

async fn run_line(ctx: LineCtx, line: LineId) {
    let accepted = tokio::time::timeout(HANDSHAKE_TIMEOUT, handshake(&ctx, line))
        .await
        .unwrap_or_else(|_elapsed| Err(RemoteError::handshake("timed out")));
    let accepted = match accepted {
        Ok(accepted) => attached(&ctx, accepted, line),
        Err(error) => Err(error),
    };
    let (held, generation) = match accepted {
        Ok(found) => found,
        Err(error) => {
            tracing::info!(%error, "a phone's channel was refused");
            let woken = ctx
                .lines
                .with_router(|router| router.handshake_failed(line));
            ctx.lines.wake(&woken);
            ctx.lines.forget(line);
            return;
        },
    };
    serve_line(&ctx, &held, line).await;
    ctx.lines.with_router(|router| router.remove(line));
    ctx.lines.forget(line);
    held.detach(generation);
    if held.state().peer.closed().is_some() {
        held.follow(None);
    }
}

fn routed(ctx: &LineCtx, bytes: &[u8]) {
    match ctx.lines.route(bytes) {
        Routed::Opened { line, .. } => {
            let line_ctx = ctx.clone();
            ctx.tasks
                .spawn("remote phone line", run_line(line_ctx, line));
        },
        Routed::Presence { phone, online } => ctx.shared.presence(phone, online),
        Routed::Control(message) => {
            tracing::debug!(kind = %message.t, "a relay control message for this desktop");
        },
        Routed::Queued { .. } | Routed::Overflowed { .. } | Routed::Ignored => {},
    }
}

fn sweep(ctx: &LineCtx) {
    for held in ctx.shared.book.sweep() {
        ctx.shared.end(&held, None, DeskConnectionEnd::Expired);
    }
}

#[derive(Debug, Clone)]
pub(super) struct TunnelParts {
    pub(super) shared: Arc<DeskShared>,
    pub(super) ops: DeskOps,
    pub(super) key: KeyPair,
    pub(super) protocol: RemoteProtocol,
    pub(super) account: AccountId,
}

// Why: returns the relay's close code, or none when the socket just ended.
pub(super) async fn run_tunnel(
    parts: TunnelParts,
    socket: RelaySocket,
    cancel: CancellationToken,
) -> Option<u16> {
    let RelaySocket {
        outbound,
        mut inbound,
        pump: _pump,
    } = socket;
    let router = DesktopRouter::new(parts.key.public.peer_id(), RouterLimits::default());
    let ctx = LineCtx {
        lines: Arc::new(TunnelLines::new(router, outbound)),
        ops: parts.ops,
        tasks: Arc::new(TaskSet::default()),
        shared: Arc::clone(&parts.shared),
        key: parts.key,
        protocol: parts.protocol,
        account: parts.account,
    };
    ctx.shared.set_live(Some(Arc::clone(&ctx.lines)));
    let mut sweeper = tokio::time::interval(SWEEP_EVERY);
    let code = loop {
        tokio::select! {
            () = cancel.cancelled() => break None,
            _ = sweeper.tick() => sweep(&ctx),
            frame = inbound.recv() => match frame {
                Some(RelayFrame::Message(bytes)) => routed(&ctx, &bytes),
                Some(RelayFrame::Closed(code)) => break Some(code),
                None => break None,
            },
        }
    };
    let failed = RemoteError::closed(format!("relay:{}", code.unwrap_or(1006)));
    let lines = ctx.lines.with_router(|router| router.link_failed(&failed));
    ctx.lines.wake(&lines);
    ctx.shared.set_live(None);
    ctx.tasks.abort_all();
    ctx.shared.touch();
    code
}

// Why: remote control stopped; every phone hears why before the socket goes.
pub(super) fn close_all(shared: &DeskShared) {
    let lines = shared.live();
    for held in shared.book.all() {
        shared.end(&held, lines.as_deref(), DeskConnectionEnd::Stopped);
        if let Some(phone) = shared.book.remove(&held.key.peer_id()) {
            phone.follow(None);
        }
    }
}
