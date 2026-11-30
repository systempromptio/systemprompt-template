//! How the live state takes in what the tokio side reports: the accounts
//! and the sync, the session list, the open session's reads, its store
//! changes and engine events as the reply streams in, the models, and the
//! engine's word on a send or an answer, and what the instance admits.

use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::{Change, Session};
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_ui_views::composer::SendPhase;
use systemprompt_ui_views::signin::SignInStage;
use systemprompt_ui_views::transcript::{Load, Source, TranscriptRows};

use super::effect::{Listed, Loaded};
use super::{Admissions, Effect, Event, Gate, LiveApp, OpenSession, gate, links};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

impl LiveApp {
    pub fn on(&mut self, event: Event) {
        match event {
            Event::Accounts(snapshot) => self.on_accounts(snapshot),
            Event::Sync(status) => {
                if matches!(status, SyncStatus::Synced { .. }) {
                    self.push(Effect::LoadModels);
                }
                self.sync = Some(status);
            },
            Event::Probed {
                address,
                result,
                offer,
            } => gate::probed(self, &address, result, &offer),
            Event::SignInEnded(outcome) => gate::ended(self, outcome),
            Event::Trusted(_) => self.trusting = false,
            Event::Discovered(offer) => self.admissions.offer = offer,
            Event::Enabled(enabled) => self.admissions.enabled = enabled,
            Event::Sessions(result) => self.listed(result),
            Event::ProjectChosen(Ok(Some(directory))) => {
                links::open_project(self, directory);
            },
            Event::ProjectChosen(Ok(None)) => {},
            Event::ProjectChosen(Err(cause)) => self.composer.failed(cause),
            Event::Loaded { id, result } => {
                if self.current() == Some(&id) {
                    self.loaded(result);
                }
            },
            Event::Changes(changes) => self.on_changes(&changes),
            Event::Engine(events) => self.on_events(&events),
            Event::Lagged => {
                if let Some(id) = self.current().cloned() {
                    self.push(Effect::Load(id));
                }
                self.list_sessions();
            },
            Event::Models(models) => {
                self.models_loaded = true;
                // Why: an empty list is one that has not arrived (the
                // instance's models come with its first sync), so it says
                // nothing about a saved choice; only a list that lacks the
                // model drops it.
                if let Some(id) = &self.model
                    && !models.is_empty()
                    && !models.iter().any(|m| &m.id == id)
                {
                    self.model = None;
                }
                self.models = models;
            },
            Event::Started(Ok(session)) => self.started(session),
            Event::Started(Err(cause)) | Event::Sent { result: Err(cause), .. } => {
                self.composer.failed(cause);
            },
            Event::Sent { result: Ok(()), .. } => self.composer.accepted(),
            Event::Replied { call, accepted } => self.replied(&call, accepted),
            Event::Answered { call, accepted } => self.answered(&call, accepted),
        }
        self.follow_busy();
    }

    // Why: the transcript draws its reply row from the moment a message is
    // sent until the run ends (NF-25), so it is told after every event and
    // every send.
    pub(super) fn follow_busy(&mut self) {
        let sent = matches!(self.composer.phase, SendPhase::Sending | SendPhase::Streaming);
        let running = self.open.as_ref().is_some_and(OpenSession::is_busy);
        self.transcript.busy = self.open.is_some() && (sent || running);
    }

    // Why: the gate follows the accounts: it opens on a launch already signed
    // in and closes over the window when the credential is refused later. A
    // first key from the instance just signed in to is trusted as it is
    // offered; a changed key is never trusted here.
    pub(super) fn on_accounts(&mut self, snapshot: AccountsSnapshot) {
        let needs = snapshot.needs_sign_in();
        let offer = snapshot
            .offers
            .iter()
            .find(|o| Some(&o.account) == snapshot.active.as_ref() && o.offer.pinned.is_none())
            .map(|o| (o.account.clone(), o.offer.offered.clone()));
        self.accounts = snapshot;
        if needs && self.gate.is_none() {
            let stage = if self.accounts.accounts.is_empty() {
                SignInStage::Welcome
            } else {
                SignInStage::Instance {
                    checking: false,
                    problem: None,
                }
            };
            self.gate = Some(Gate::at(stage));
            self.live = false;
            self.admissions = Admissions::default();
        } else if !needs && self.gate.is_none() && !self.live {
            self.signed_in();
        }
        if let Some((account, key)) = offer.filter(|_| !self.trusting) {
            self.trusting = true;
            self.push(Effect::Trust { account, key });
        }
    }

    pub(super) fn signed_in(&mut self) {
        self.live = true;
        self.list_sessions();
        self.push(Effect::LoadModels);
        if let Some(account) = self.accounts.active_account() {
            self.push(Effect::Discover(account.url.clone()));
        }
        self.push(Effect::FocusInput);
    }

    // Why: the list is read again from the open project, its failure
    // cleared until the read says otherwise. With no project chosen there
    // is nothing to read.
    pub(super) fn list_sessions(&mut self) {
        self.list_failed = None;
        self.listing = self.project.is_some();
        if let Some(project) = self.project.clone() {
            self.push(Effect::ListSessions(project));
        }
    }

    fn listed(&mut self, result: Result<Listed, String>) {
        self.listing = false;
        let Listed { roots, children } = match result {
            Ok(listed) => listed,
            Err(cause) => {
                self.list_failed = Some(cause);
                return;
            },
        };
        self.list_failed = None;
        self.sessions.replace(roots, children);
        if let Some(id) = self.restore.take().filter(|id| self.sessions.contains(id)) {
            self.select(id);
        }
    }

    fn loaded(&mut self, result: Result<Loaded, String>) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        match result {
            Ok(loaded) => {
                open.load(loaded);
                self.dock_pending();
                self.dock_questions();
                self.rebuild();
            },
            Err(cause) => {
                open.reading = false;
                self.transcript.load = Load::Failed { cause };
            },
        }
    }

    fn on_changes(&mut self, changes: &[Change]) {
        let mut effect = ModelEffect::Unchanged;
        for change in changes {
            match change {
                Change::SessionCreated(s) | Change::SessionUpdated(s)
                    if Some(&s.directory) == self.project.as_ref() =>
                {
                    self.sessions.upsert(s.as_ref().clone());
                },
                Change::SessionDeleted { id, .. } => {
                    self.sessions.remove(id);
                },
                _ => {},
            }
            if let Some(open) = self.open.as_mut() {
                effect = effect.merge(open.apply_change(change));
            }
        }
        let deltas = changes
            .iter()
            .filter(|c| matches!(c, Change::PartDelta { .. }))
            .count();
        tracing::debug!(changes = changes.len(), deltas, ?effect, "store changes reach the open session");
        self.settle(effect);
    }

    fn on_events(&mut self, events: &[EngineEvent]) {
        let mut effect = ModelEffect::Unchanged;
        for event in events {
            match event {
                EngineEvent::Status { session, status } => {
                    self.statuses.insert(session.clone(), status.clone());
                    if self.current() == Some(session) {
                        self.follow_status(status);
                    }
                },
                EngineEvent::PermissionResolved { id, reply, .. } => {
                    let call = self.open.as_ref().and_then(|o| {
                        o.permissions
                            .iter()
                            .find(|a| &a.id == id)
                            .map(|a| a.call_id.as_str().to_owned())
                    });
                    if let Some(call) = call {
                        self.decided_elsewhere(&call, reply);
                    }
                },
                EngineEvent::QuestionResolved { id, .. } => {
                    let call = self.open.as_ref().and_then(|o| {
                        o.questions
                            .iter()
                            .find(|a| &a.id == id)
                            .map(|a| a.call_id.as_str().to_owned())
                    });
                    if let Some(call) = call {
                        self.question_elsewhere(&call);
                    }
                },
                EngineEvent::SessionError { session, error } if self.current() == Some(session) => {
                    self.composer.failed(error.message.clone());
                },
                EngineEvent::ModelsChanged => self.push(Effect::LoadModels),
                _ => {},
            }
            if let Some(open) = self.open.as_mut() {
                effect = effect.merge(open.apply_event(event));
            }
        }
        self.dock_pending();
        self.dock_questions();
        self.settle(effect);
    }

    fn follow_status(&mut self, status: &RunStatus) {
        match status {
            RunStatus::Idle if self.composer.is_streaming() => {
                self.composer.phase = SendPhase::Idle;
            },
            RunStatus::Busy | RunStatus::Retry { .. }
                if matches!(self.composer.phase, SendPhase::Idle) =>
            {
                self.composer.phase = SendPhase::Streaming;
            },
            _ => {},
        }
    }

    fn settle(&mut self, effect: ModelEffect) {
        match effect {
            ModelEffect::Unchanged => {},
            ModelEffect::Changed => self.rebuild(),
            ModelEffect::Reload => {
                if let Some(id) = self.current().cloned() {
                    self.push(Effect::Load(id));
                }
            },
        }
    }

    // Why: the rows are core's, built from what is held now; the transcript
    // keeps the reader at the end on its own while they follow it, and the
    // view draws each batch as it lands, with no motion per token (N1).
    pub(super) fn rebuild(&mut self) {
        let Some(open) = self.open.as_ref() else {
            return;
        };
        let rows = TranscriptRows::build(Source {
            messages: open.visible(),
            approvals: &self.transcript.approvals,
            now_ms: now_ms(),
            earlier: 0,
        });
        self.transcript.set_rows(rows);
        if open.loaded {
            self.transcript.load = Load::Ready;
        }
    }

    fn started(&mut self, session: Session) {
        self.sessions.upsert(session.clone());
        let mut open = OpenSession::new(session.id.clone());
        open.session = Some(session);
        open.loaded = true;
        self.open = Some(open);
        self.rebuild();
    }
}
