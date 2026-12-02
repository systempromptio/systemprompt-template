//! A local session's record on the instance, as the window keeps it:
//!
//! whether the instance admits this device's sessions, which sessions are
//! attached (every one open in a tab or running) and where each one's upload
//! stands, read as one fact in the details panel.
//!
//! The tokio side is `publishing_run`; a control decided on another device
//! reaches the engine there and comes back through the engine's events like a
//! local answer.

use std::collections::{HashMap, HashSet};

use systemprompt_device::protocol::ids::AccountId;
use systemprompt_engine::run::RunStatus;
use systemprompt_engine::run::publish::{PublishRefusal, PublishState};
use systemprompt_engine::store::SessionId;

use super::{Effect, LiveApp};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishingEffect {
    // Why: read again whether the instance admits this device's sessions,
    // after a sign-in, a sign-out or an applied sync.
    Evaluate,
    Attach(SessionId),
    Detach(SessionId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishingEvent {
    // Why: every attachment the tokio side held is gone after an answer, so
    // the window attaches what it wants again.
    Admitted(bool),
    State { id: SessionId, state: PublishState },
}

#[derive(Debug, Clone, Default)]
pub struct Published {
    admitted: bool,
    account: Option<AccountId>,
    // Why: the attached sessions; a state is absent until the first one is
    // heard.
    states: HashMap<SessionId, Option<PublishState>>,
}

impl Published {
    #[must_use]
    pub const fn admitted(&self) -> bool {
        self.admitted
    }

    #[must_use]
    pub fn is_attached(&self, id: &SessionId) -> bool {
        self.states.contains_key(id)
    }
}

const fn refusal(reason: &PublishRefusal) -> &'static str {
    match reason {
        PublishRefusal::NotAdmitted => "the instance does not take sessions from this device",
        PublishRefusal::NotOwner => "this session belongs to another device",
        PublishRefusal::Gap { .. } => "the instance is missing earlier events",
        PublishRefusal::Unopened => "the instance has no record of this session",
        PublishRefusal::Conflict { .. } => "the instance holds a different copy of this session",
        PublishRefusal::Stalled => "the instance took none of the upload",
    }
}

fn waiting(count: usize) -> String {
    if count == 1 {
        "1 event waiting".to_owned()
    } else {
        format!("{count} events waiting")
    }
}

#[must_use]
pub fn state_line(state: &PublishState, instance: &str) -> String {
    match state {
        PublishState::Synced => format!("Synced to {instance}"),
        PublishState::Pending { unacknowledged } => waiting(*unacknowledged),
        PublishState::Offline { unacknowledged } => {
            format!("Offline: {}", waiting(*unacknowledged))
        },
        PublishState::Refused { reason, .. } => format!("Refused: {}", refusal(reason)),
    }
}

impl LiveApp {
    // Why: admission belongs to the signed-in account, so it is read again
    // only when that account changes, not on every snapshot.
    pub(super) fn publishing_accounts(&mut self) {
        let account = if self.accounts.needs_sign_in() {
            None
        } else {
            self.accounts.active.clone()
        };
        if account == self.publishing.account {
            return;
        }
        self.publishing.account = account;
        self.publishing.admitted = false;
        self.publishing.states.clear();
        self.push(Effect::Publishing(PublishingEffect::Evaluate));
    }

    pub(super) fn on_publishing(&mut self, heard: PublishingEvent) {
        match heard {
            PublishingEvent::Admitted(admitted) => {
                self.publishing.admitted = admitted;
                self.publishing.states.clear();
            },
            PublishingEvent::State { id, state } => {
                if let Some(held) = self.publishing.states.get_mut(&id) {
                    *held = Some(state);
                }
            },
        }
    }

    // Why: run as the effects leave, so a session opened, created, closed
    // or gone idle by any path is attached once and dropped once.
    pub(super) fn follow_publishing(&mut self) {
        if !self.publishing.admitted {
            return;
        }
        let mut wanted: HashSet<SessionId> = self.opened.ids().iter().cloned().collect();
        wanted.extend(self.current().cloned());
        wanted.extend(
            self.statuses
                .iter()
                .filter(|(_, status)| !matches!(status, RunStatus::Idle))
                .map(|(id, _)| id.clone()),
        );
        let gone: Vec<SessionId> = self
            .publishing
            .states
            .keys()
            .filter(|id| !wanted.contains(*id))
            .cloned()
            .collect();
        for id in gone {
            self.publishing.states.remove(&id);
            self.push(Effect::Publishing(PublishingEffect::Detach(id)));
        }
        let mut fresh: Vec<SessionId> = wanted
            .into_iter()
            .filter(|id| !self.publishing.states.contains_key(id))
            .collect();
        fresh.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        for id in fresh {
            self.publishing.states.insert(id.clone(), None);
            self.push(Effect::Publishing(PublishingEffect::Attach(id)));
        }
    }

    // Why: the open session's record as one line; absent while the instance
    // admits no device sessions or before its first state is heard.
    #[must_use]
    pub fn record_fact(&self) -> Option<String> {
        if !self.publishing.admitted {
            return None;
        }
        let state = self.publishing.states.get(self.current()?)?.as_ref()?;
        let instance = self
            .accounts
            .active_account()
            .map_or("the instance", |account| account.label.as_str());
        Some(state_line(state, instance))
    }
}
