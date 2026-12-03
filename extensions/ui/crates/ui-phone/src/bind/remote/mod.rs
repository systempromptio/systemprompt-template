//! Core's remote control mapped onto the remote pages' state: the phase of
//! the link, the paired desktop, its sessions, and one session's turns.

mod session;

use chrono::{DateTime, Utc};
use systemprompt_identifiers::DeviceId;
use systemprompt_identifiers::engine::SessionId;
use systemprompt_mobile::{PairedRow, PairedStatus, RemotePhase, RemoteSnapshot};

use crate::live::RemoteUpdate;
use crate::state::remote::{
    PhoneRemoteLoad, PhoneRemoteState, RemoteDesktopRow, RemoteLink, RemotePairStep,
    RemotePairedDesktop, RemoteScreen, RemoteSessionRow, RemoteStatus,
};

pub(crate) fn apply(r: &mut PhoneRemoteState, update: RemoteUpdate) {
    match update {
        RemoteUpdate::State(snapshot) => state(r, &snapshot),
        RemoteUpdate::Session(open) => {
            if r.screen == RemoteScreen::Session {
                r.session = session::session(&open, r.now);
            }
        },
        RemoteUpdate::Offer(offer) => r.step = RemotePairStep::Confirm(offer),
        RemoteUpdate::PairFailed(failure) => r.step = RemotePairStep::Failed(failure),
        RemoteUpdate::Paired(desktop) => paired(r, desktop),
        RemoteUpdate::Unpaired => unpaired(r),
        RemoteUpdate::Failed(fault) => r.fault = Some(fault),
    }
}

fn paired(r: &mut PhoneRemoteState, desktop: RemotePairedDesktop) {
    r.step = RemotePairStep::Enter;
    r.screen = RemoteScreen::Sessions;
    r.desktop = Some(desktop.id.clone());
    r.paired = Some(desktop);
}

fn unpaired(r: &mut PhoneRemoteState) {
    r.paired = None;
    r.desktop = None;
    r.desktops.clear();
    r.sessions.clear();
    r.session = None;
    r.load = PhoneRemoteLoad::Ready;
    // Why: a pairing in progress keeps its page; only a desktop's own pages
    // close when there is no desktop.
    if matches!(r.screen, RemoteScreen::Sessions | RemoteScreen::Session) {
        r.screen = RemoteScreen::Desktops;
    }
}

const fn link(phase: RemotePhase) -> RemoteLink {
    match phase {
        RemotePhase::Unpaired | RemotePhase::Refused { .. } => RemoteLink::Offline,
        RemotePhase::Pairing | RemotePhase::Connecting => RemoteLink::Connecting,
        RemotePhase::Connected => RemoteLink::Connected,
        RemotePhase::Reconnecting { attempt, .. } => RemoteLink::Reconnecting { attempt },
        RemotePhase::Revoked => RemoteLink::Revoked,
        RemotePhase::KeyChanged => RemoteLink::KeyChanged,
    }
}

// Why: a phone that paired before this run (its vault kept the desktop)
// has no code to name the desktop by, so it takes this one id.
fn kept(r: &mut PhoneRemoteState) -> Option<RemotePairedDesktop> {
    if r.paired.is_none() {
        r.paired = Some(RemotePairedDesktop {
            id: DeviceId::try_new("desk-paired").ok()?,
            instance: String::new(),
        });
    }
    r.paired.clone()
}

fn desktop_row(r: &mut PhoneRemoteState, snapshot: &RemoteSnapshot) -> Option<RemoteDesktopRow> {
    let desktop = kept(r)?;
    let online = snapshot.phase == RemotePhase::Connected;
    let earlier = r.desktops.first().and_then(|d| d.last_seen);
    let name = if snapshot.desktop.is_empty() {
        desktop.instance.clone()
    } else {
        snapshot.desktop.clone()
    };
    Some(RemoteDesktopRow {
        id: desktop.id,
        name,
        instance: desktop.instance,
        online,
        last_seen: if online { Some(r.now) } else { earlier },
    })
}

fn state(r: &mut PhoneRemoteState, snapshot: &RemoteSnapshot) {
    r.load = PhoneRemoteLoad::Ready;
    if snapshot.phase == RemotePhase::Unpaired {
        if r.step != RemotePairStep::Pairing {
            unpaired(r);
        }
        return;
    }
    r.link = link(snapshot.phase);
    r.desktops = desktop_row(r, snapshot).into_iter().collect();
    r.sessions = snapshot
        .sessions
        .iter()
        .filter(|row| row.parent_id.is_none())
        .filter_map(|row| session_row(row, r.now))
        .collect();
    if snapshot.phase == RemotePhase::Connected || !r.sessions.is_empty() {
        r.sessions_load = PhoneRemoteLoad::Ready;
    }
    if let Some(open) = &mut r.session
        && let Some(row) = r.sessions.iter().find(|row| row.id == open.row.id)
    {
        open.row = row.clone();
    }
}

const fn status(status: PairedStatus) -> RemoteStatus {
    match status {
        PairedStatus::Working => RemoteStatus::Working,
        PairedStatus::NeedsYou => RemoteStatus::NeedsYou,
        PairedStatus::Done => RemoteStatus::Done,
        PairedStatus::Error => RemoteStatus::Error,
    }
}

pub(super) fn session_row(row: &PairedRow, now: DateTime<Utc>) -> Option<RemoteSessionRow> {
    Some(RemoteSessionRow {
        id: SessionId::parse(&row.id).ok()?,
        title: row.title.clone(),
        project: row.project.clone(),
        status: status(row.status),
        updated: DateTime::from_timestamp_millis(row.updated).unwrap_or(now),
        background: row.background,
    })
}
