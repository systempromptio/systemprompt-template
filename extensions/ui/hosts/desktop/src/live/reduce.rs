//! How the live state takes in what the tokio side reports:
//!
//! the accounts and the sync, the session list, the open session's reads, its
//! store changes and engine events as the reply streams in, the models, and the
//! engine's word on a send or an answer, and what the instance admits.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::store::Change;
use systemprompt_models::session::run::ModelSpec;
use systemprompt_ui_views::signin::SignInStage;
use systemprompt_ui_views::transcript::Load;

use super::effect::{Listed, Loaded};
use super::error::LiveError;
use super::publishing::PublishingEffect;
use super::{Admissions, Effect, Event, Gate, LiveApp, gate, gate_floor, links, work};

impl LiveApp {
    pub fn on(&mut self, event: Event) {
        match event {
            Event::Work(heard) => work::work_event(self, heard),
            Event::Kept(heard) => super::artifact::kept::on_event(self, heard.0),
            Event::Platform(heard) => super::platform_requests::on_platform(self, heard),
            Event::Notifications(heard) => self.on_notices(heard),
            Event::Brain(heard) => self.on_brain(heard),
            Event::Governance(heard) => self.on_governance(heard),
            Event::Drive(heard) => self.on_drive(heard),
            Event::Members(heard) => super::members::heard(self, heard),
            Event::Scheduled(heard) => super::scheduled::on_event(self, heard),
            Event::Desks(heard) => super::scheduled::desks::on_event(self, heard),
            Event::DriveAction(answer) => super::drive::ui::answered(self, answer),
            Event::DriveUi(heard) => super::drive::ui::on_event(self, &heard),
            Event::DriveEdit(heard) => super::drive::edit::on_event(self, heard),
            Event::Rules(heard) => self.on_rules(heard),
            Event::Servers(heard) => self.on_servers(heard),
            Event::Catalog(heard) => self.on_catalog(heard),
            Event::Update(heard) => self.on_update(heard),
            Event::Composer(heard) => self.on_composer(heard),
            Event::Edits(heard) => self.on_edits(heard),
            Event::Publishing(heard) => self.on_publishing(heard),
            Event::SyncWaitElapsed(round) => self.sync_wait_elapsed(round),
            Event::Accounts(snapshot) => self.on_accounts(snapshot),
            Event::Sync(status) => self.on_sync(status),
            Event::Probed {
                address,
                result,
                offer,
                clients,
            } => gate_floor::probed(self, &address, result, &offer, &clients),
            Event::FloorUpdateProgress(percent) => gate_floor::update_progress(self, percent),
            Event::FloorUpdated(result) => gate_floor::updated(self, result),
            Event::SignInEnded(outcome) => gate::ended(self, outcome),
            Event::Trusted(result) => self.key_trusted(result),
            Event::Discovered(offer) => self.on_discovered(offer),
            Event::Enabled(enabled) => self.on_enabled(enabled),
            Event::Sessions(result) => self.listed(result),
            Event::ProjectChosen(Ok(Some(directory))) => self.project_chosen(directory),
            Event::ProjectChosen(Ok(None)) => {},
            Event::ProjectChosen(Err(cause)) | Event::Started(Err(cause)) => {
                self.composer.failed(cause.to_string());
            },
            Event::Loaded { id, result } => {
                if self.current() == Some(&id) {
                    self.loaded(result);
                }
            },
            Event::Changes(changes) => self.changed(&changes),
            Event::Engine(events) => {
                self.follow_servers(&events);
                self.on_events(&events);
            },
            Event::Lagged => self.lagged(),
            Event::Models(models) => self.on_models(models),
            Event::Started(Ok(session)) => self.started(session),
            Event::Sent {
                id,
                result: Err(cause),
            } => self.send_failed(&id, cause.to_string()),
            Event::Sent { result: Ok(()), .. } => self.composer.accepted(),
            Event::Replied { call, accepted } => self.replied(&call, accepted),
            Event::Answered { call, accepted } => self.answered(&call, accepted),
            Event::Compacted { id, result } => self.compacted(&id, result),
            Event::Deleted { id, result } => self.deleted(&id, result),
            Event::SignedOut(result) => self.signed_out(result),
            Event::PrefsSaved(result) => self.prefs_saved(result),
            Event::ToastsDue => self.toasts_due(),
            Event::LogsRevealed(result) => self.logs_revealed(result),
            Event::CopiedElapsed(key) => self.copied_elapsed(&key),
            Event::ThinkingTicked => self.thinking_ticked(),
        }
        self.follow_busy();
        self.sync_dock();
    }

    fn on_discovered(
        &mut self,
        offer: systemprompt_harness::client::screen::destinations::DestinationsModel,
    ) {
        self.admissions.offer = offer;
        self.follow_admissions();
        super::destinations::follow_discovery(self);
    }

    fn on_enabled(&mut self, enabled: Option<Vec<String>>) {
        self.admissions.enabled = enabled;
        self.follow_admissions();
        self.push(Effect::Publishing(PublishingEffect::Evaluate));
    }

    fn on_sync(&mut self, status: SyncStatus) {
        if matches!(status, SyncStatus::Synced { .. }) {
            self.push(Effect::LoadModels);
            super::destinations::discover_on_sync(self);
            super::drive::ui::reread_unreached(self);
        }
        self.sync_heard(&status);
        self.sync = Some(status);
        self.settle_offline_retry();
        super::accounts::sync_heard(self);
    }

    fn changed(&mut self, changes: &[Change]) {
        self.on_changes(changes);
        for change in changes {
            work::on_change(self, change);
        }
    }

    fn project_chosen(&mut self, directory: std::path::PathBuf) {
        if links::open_project(self, directory.clone()) {
            self.remember_project(directory);
        }
    }

    fn thinking_ticked(&mut self) {
        self.thinking_tick = false;
        self.rebuild();
    }

    fn copied_elapsed(&mut self, key: &str) {
        if self.transcript.copied.as_deref() == Some(key) {
            self.transcript.copied = None;
        }
    }

    fn lagged(&mut self) {
        if let Some(id) = self.current().cloned() {
            self.push(Effect::Load(id));
        }
        self.list_sessions();
    }

    // Why: an empty list is one that has not arrived (the instance's models
    // come with its first sync), so it says nothing about a saved choice;
    // only a list that lacks the model drops it.
    fn on_models(&mut self, models: Vec<ModelSpec>) {
        self.models_loaded = true;
        if let Some(id) = &self.model
            && !models.is_empty()
            && !models.iter().any(|m| &m.id == id)
        {
            self.model = None;
        }
        let mut models = models;
        super::cloud_models::cloud_last(&mut models);
        self.models = models;
    }

    // Why: the gate follows the accounts: it opens on a launch already signed
    // in and closes over the window when the credential is refused later. A
    // key on offer is never trusted here: it is put to the person
    // (`key_trust`).
    pub(super) fn on_accounts(&mut self, snapshot: AccountsSnapshot) {
        let needs = snapshot.needs_sign_in();
        self.accounts = snapshot;
        super::members::messages::follow_account(self);
        self.follow_rollout_org();
        self.close_settled_review();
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
        self.follow_key_offer();
        self.publishing_accounts();
        super::accounts::follow_accounts(self);
    }

    pub(super) fn signed_in(&mut self) {
        self.live = true;
        self.list_sessions();
        self.push(Effect::LoadModels);
        if let Some(account) = self.accounts.active_account() {
            self.push(Effect::Discover(account.url.clone()));
        }
        self.push(Effect::FocusInput);
        self.begin_sync_wait();
        self.update_signed_in();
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

    fn listed(&mut self, result: Result<Listed, LiveError>) {
        self.listing = false;
        let Listed { roots, children } = match result {
            Ok(listed) => listed,
            Err(cause) => {
                self.list_failed = Some(cause.to_string());
                return;
            },
        };
        self.list_failed = None;
        self.sessions.replace(roots, children);
        self.opened.retain(|id| self.sessions.contains(id));
        super::shell_extras::follow_projects(self);
        if let Some(id) = self.restore.take().filter(|id| self.sessions.contains(id)) {
            self.select(id);
        }
    }

    fn loaded(&mut self, result: Result<Loaded, LiveError>) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        match result {
            Ok(loaded) => {
                open.load(loaded);
                self.dock_pending();
                self.dock_questions();
                self.rebuild();
                self.follow_changes();
                self.resolve_revert_link();
            },
            Err(cause) => {
                open.reading = false;
                self.transcript.load = Load::Failed {
                    cause: cause.to_string(),
                };
            },
        }
    }
}
