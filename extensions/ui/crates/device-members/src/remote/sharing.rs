//! The live line: the sessions phones drive now, and stopping a phone's
//! hold on them.
//!
//! A session a phone opened is driven until the phone's session ends or the
//! desktop stops sharing it. Stopping tells the phone why
//! ([`DeskEvent::SharingStopped`]) and removes the session from its list
//! ([`DeskEvent::SessionRemoved`]); from then on that phone's session hears
//! nothing of it and is refused every request on it.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use systemprompt::engine::run::RunStatus;
use systemprompt::engine::store::SessionId;

use super::handle::RemoteDeskHandle;
use super::peers::PhoneLink;
use super::shared::{DeskShared, now_ms};
use super::view::{DeskDrive, DeskTurn};
use super::wire::{DeskEvent, DeskShareEnd};

const fn turn(status: &RunStatus) -> DeskTurn {
    match status {
        RunStatus::Idle => DeskTurn::Idle,
        RunStatus::Busy => DeskTurn::Running,
        RunStatus::Retry { attempt, .. } => DeskTurn::Retrying { attempt: *attempt },
    }
}

fn withhold(shared: &DeskShared, link: &PhoneLink, session: &SessionId) -> bool {
    let lines = shared.live();
    let mut state = link.state();
    if !state.opened.remove(session) {
        return false;
    }
    state.since.remove(session);
    if let Some(stream) = state.events {
        let told = [
            DeskEvent::SharingStopped {
                session_id: session.clone(),
                reason: DeskShareEnd::StoppedOnDesktop,
            },
            DeskEvent::SessionRemoved {
                session_id: session.clone(),
            },
        ];
        for event in &told {
            state.put(stream, &event.line(), false);
        }
    }
    state.withheld.insert(session.clone());
    if let Some(lines) = lines
        && let Err(error) = state.flush(&lines, now_ms())
    {
        tracing::debug!(%error, "a phone did not hear that sharing stopped");
    }
    drop(state);
    true
}

impl RemoteDeskHandle {
    pub(super) fn driving(&self) -> Vec<DeskDrive> {
        let shared = &self.shared;
        let engine = shared.attached().map(|attached| attached.ops.engine);
        let mut driving = Vec::new();
        for link in shared.book.all() {
            let phone_name = shared.label(&link.key);
            let state = link.state();
            if state.peer.closed().is_some() {
                continue;
            }
            driving.extend(state.since.iter().map(|(session, since)| {
                DeskDrive {
                    session_id: session.clone(),
                    phone: link.key.peer_id(),
                    phone_name: phone_name.clone(),
                    since: *since,
                    turn: engine
                        .as_ref()
                        .map_or(DeskTurn::Idle, |engine| turn(&engine.status(session))),
                }
            }));
        }
        driving.sort_by(|a, b| {
            a.since
                .cmp(&b.since)
                .then_with(|| a.session_id.as_str().cmp(b.session_id.as_str()))
        });
        driving
    }

    pub fn stop_sharing(&self, session: &SessionId) -> usize {
        let stopped = self
            .shared
            .book
            .all()
            .iter()
            .filter(|link| withhold(&self.shared, link, session))
            .count();
        self.shared.touch();
        stopped
    }

    pub fn stop_sharing_all(&self) -> usize {
        let mut stopped = 0;
        for link in self.shared.book.all() {
            let sessions: Vec<SessionId> = link.state().opened.iter().cloned().collect();
            stopped += sessions
                .iter()
                .filter(|session| withhold(&self.shared, &link, session))
                .count();
        }
        self.shared.touch();
        stopped
    }

    pub fn acknowledge_key_change(&self) -> Result<bool, super::RemoteDeskError> {
        let ledger = self
            .shared
            .ledger
            .get()
            .ok_or(super::RemoteDeskError::Detached)?;
        let acknowledged = ledger.acknowledge_key_change()?;
        self.shared.touch();
        Ok(acknowledged)
    }
}
