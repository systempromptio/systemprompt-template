//! The bridge between the window and the tokio side.
//!
//! The window's state queues [`Effect`]s; [`settle`] hands them to the runtime,
//! and every result, store change, engine event and account or sync change
//! comes back through Rune's `AppHandle::update`, which applies it on the UI
//! thread and wakes the window. Feeds are drained in batches at most once a
//! frame, so a streaming reply costs one update per frame, not one per token.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use rune::FileDialogOptions;

use super::error::LiveError;
use super::launch::LaunchError;
use systemprompt_ui_views::components::theme::rune::{AppHandle, Tx};
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::docks::DOCK_FOCUS;
use tokio::runtime::Handle;

use super::composer::deliver;
use super::destinations::{brain, drive, governance, notifications};
use super::listing::{discover, list, load, rediscover};
use super::services::Services;
use super::{Effect, Event, LiveApp, rules, settings_agents, settings_servers, sync_wait};
use crate::platform::keep_awake::Hold;

const CHOOSE_PROJECT: &str = "Choose a folder";
// Why: how long a message's Copy reads Copied.
const COPIED_FOR: Duration = Duration::from_millis(1500);
const THINKING_TICK: Duration = Duration::from_secs(1);

systemprompt_ui_views::components::opaque_debug!(ServiceLink);

pub struct ServiceLink {
    pub services: Services,
    pub(super) runtime: Handle,
    pub(super) handle: AppHandle<LiveApp>,
    pub(super) hold: Mutex<Hold>,
    applied: AtomicU8,
}

static LINK: OnceLock<ServiceLink> = OnceLock::new();

pub fn connect(
    services: Services,
    runtime: Handle,
    handle: AppHandle<LiveApp>,
    applied: u8,
) -> Result<&'static ServiceLink, LaunchError> {
    let link = ServiceLink {
        services,
        runtime,
        handle,
        hold: Mutex::new(Hold::default()),
        applied: AtomicU8::new(applied),
    };
    if LINK.set(link).is_err() {
        return Err(LaunchError::Twice);
    }
    LINK.get().ok_or(LaunchError::Twice)
}

#[must_use]
pub fn link() -> Option<&'static ServiceLink> {
    LINK.get()
}

// Why: run after every handler and every arrival, so an effect never waits
// for the next input.
pub fn settle(app: &mut LiveApp) {
    super::drive::edit::flush(app);
    super::drive::ui::follow_desks(app);
    super::drive::ui::follow_share(app);
    super::shell_extras::follow_hero(app);
    let effects = app.take_effects();
    if let Some(link) = link() {
        let applied = link.applied.load(Ordering::Relaxed);
        let now = crate::platform::appearance::follow(&link.handle, applied, app.settings.theme);
        link.applied.store(now, Ordering::Relaxed);
        for effect in effects {
            link.run(effect);
        }
    }
}

impl ServiceLink {
    pub fn post(&'static self, event: Event) {
        let kind = std::mem::discriminant(&event);
        tracing::debug!(?kind, "an event is posted to the window");
        self.handle.update(move |s: &mut LiveApp, _: &mut Tx| {
            tracing::debug!(?kind, "the window applies an event");
            s.on(event);
            settle(s);
        });
    }

    fn spawn(&'static self, job: impl Future<Output = Event> + Send + 'static) {
        self.runtime.spawn(async move { self.post(job.await) });
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one element tree or match, read top to bottom"
    )]
    pub fn run(&'static self, effect: Effect) {
        tracing::debug!(effect = ?std::mem::discriminant(&effect), "an effect leaves the window");
        let s = &self.services;
        match effect {
            Effect::Work(effect) => super::work::effects::run(self, effect),
            Effect::Notifications(effect) => {
                self.spawn(notifications::run(s.notifications.clone(), effect));
            },
            Effect::Brain(effect) => self.spawn(brain::run(s.brain.clone(), effect)),
            Effect::Governance(effect) => self.spawn(async move {
                governance::run(&s.governance, &s.layout, &s.paths.engine(), effect).await
            }),
            Effect::Drive(effect) => self.spawn(drive::run(
                s.drive.clone(),
                s.drive_settings.clone(),
                effect,
            )),
            Effect::Members(effect) => {
                self.spawn(super::members::run(s.members.clone(), effect));
            },
            Effect::Scheduled(effect) => self.spawn(super::scheduled::run_on(s, effect)),
            Effect::Desks(effect) => super::scheduled::desks::run(self, effect),
            Effect::Instances(effect) => super::accounts::run(self, effect),
            Effect::Remote(effect) => super::remote::run(self, effect),
            Effect::DriveAction(request) => {
                self.spawn(super::drive::actions::answered(s, request));
            },
            Effect::DriveUi(effect) => super::drive::ui::run(self, effect),
            Effect::DriveEdit(effect) => super::drive::edit::run(self, effect),
            Effect::DriveUpload(job) => self.spawn(super::drive::actions::uploaded(
                s.drive.clone(),
                job,
                |event| self.post(event),
            )),
            Effect::Rules(effect) => {
                self.spawn(async move { rules::run(&s.layout, &s.paths.engine(), effect) });
            },
            Effect::Servers(effect) => {
                let offered = settings_servers::offered_names(s.governance.as_ref());
                self.spawn(settings_servers::run(s.engine.clone(), offered, effect));
            },
            Effect::Catalog(effect) => self.spawn(async move {
                settings_agents::run(s.engine.clone(), &s.layout, &s.paths.engine(), effect).await
            }),
            Effect::Update(effect) => super::update::run::run(self, effect),
            Effect::SyncWait(round) => self.spawn(async move {
                tokio::time::sleep(sync_wait::BOUND).await;
                Event::SyncWaitElapsed(round)
            }),
            Effect::Probe(address) => self.spawn(async move {
                let result = s.accounts.probe(&address).await;
                let offer = discover(s, &address).await;
                let clients = super::update::floor::clients(&address).await;
                Event::Probed {
                    address,
                    result,
                    offer,
                    clients,
                }
            }),
            Effect::FloorUpdate(address) => self.spawn(super::update::floor::run(self, address)),
            Effect::Discover(address) => self.spawn(rediscover(s, address, 0)),
            Effect::DiscoverAgain(address, attempt) => self.spawn(rediscover(s, address, attempt)),
            Effect::SyncNow => s.sync.sync_now(),
            Effect::SignIn(url) => self.spawn(async move {
                Event::SignInEnded(s.accounts.sign_in_browser(&url, true).outcome().await)
            }),
            Effect::CancelSignIn => s.accounts.cancel_sign_in(),
            Effect::Trust { account, key } => self.spawn(async move {
                Event::Trusted(s.accounts.trust(&account, &key).map_err(LiveError::from))
            }),
            Effect::ListSessions(directory) => {
                self.spawn(async move { Event::Sessions(list(s, &directory).await) });
            },
            Effect::Load(id) => self.spawn(async move {
                let result = load(s, &id).await.map_err(LiveError::from);
                Event::Loaded { id, result }
            }),
            Effect::Composer(effect) => super::attachments::run(self, effect),
            Effect::Publishing(effect) => super::publishing_run::run(self, effect),
            Effect::Edits(effect) => self.spawn(super::edits::run::run(s, effect)),
            // Why: a dialog is asked for through the window's own `Tx`, and
            // its answer comes back as an event like any other.
            Effect::ChooseProject => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                let options = FileDialogOptions {
                    title: CHOOSE_PROJECT.to_owned(),
                    ..FileDialogOptions::default()
                };
                tx.open_folder(options, |app: &mut LiveApp, result, _: &mut Tx| {
                    app.on(Event::ProjectChosen(result.map_err(LiveError::from)));
                    settle(app);
                });
            }),
            Effect::ChooseDriveFolder => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                let options = FileDialogOptions {
                    title: drive::CHOOSE_FOLDER.to_owned(),
                    ..FileDialogOptions::default()
                };
                tx.open_folder(options, |app: &mut LiveApp, result, _: &mut Tx| {
                    app.on(Event::Drive(drive::DriveEvent::FolderChosen(
                        drive::folder_chosen(result),
                    )));
                    settle(app);
                });
            }),
            Effect::FocusInput => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                tx.focus_when_shown(INPUT_KEY, false);
            }),
            Effect::FocusDock => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                tx.focus_when_shown(DOCK_FOCUS, false);
            }),
            Effect::FocusReason(key) => self.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                tx.focus_when_shown(key, true);
            }),
            Effect::LoadModels => self.spawn(async move { Event::Models(s.engine.models()) }),
            Effect::Start {
                directory,
                outgoing,
            } => self.spawn(async move {
                let session = match s.engine.create(&directory).await {
                    Ok(session) => session,
                    Err(e) => return Event::Started(Err(e.into())),
                };
                let id = session.id.clone();
                let directory = session.directory.clone();
                self.post(Event::Started(Ok(session)));
                let result = deliver(s, id.clone(), directory, outgoing).await;
                Event::Sent { id, result }
            }),
            Effect::Send {
                id,
                directory,
                outgoing,
            } => self.spawn(async move {
                let result = deliver(s, id.clone(), directory, outgoing).await;
                Event::Sent { id, result }
            }),
            Effect::Abort(id) => {
                // Why: discard-ok: false only says no run was going; the composer is idle
                // either way.
                let _idle = s.engine.abort(&id);
            },
            Effect::Reply {
                call,
                permission,
                reply,
            } => {
                let accepted = s.engine.reply_permission(&permission, reply);
                self.post(Event::Replied { call, accepted });
            },
            Effect::Answer {
                call,
                question,
                answers,
            } => {
                let accepted = s.engine.answer_question(&question, answers);
                self.post(Event::Answered { call, accepted });
            },
            Effect::Compact(id) => self.spawn(async move {
                let result = s.engine.compact(&id).await.map_err(LiveError::from);
                Event::Compacted { id, result }
            }),
            Effect::Delete(id) => self.spawn(async move {
                let result = s.engine.delete(&id).await.map_err(LiveError::from);
                Event::Deleted { id, result }
            }),
            Effect::SignOut(id) => {
                let result = s.accounts.sign_out(&id).map_err(LiveError::from);
                self.post(Event::SignedOut(result));
            },
            Effect::SavePrefs(prefs) => self.spawn(async move {
                let path = s.paths.window_file();
                let written = tokio::task::spawn_blocking(move || prefs.save(&path)).await;
                Event::PrefsSaved(match written {
                    Ok(result) => result.map_err(LiveError::from),
                    Err(e) => Err(e.into()),
                })
            }),
            Effect::Copy(text) => self.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                tx.copy(text);
            }),
            Effect::Platform(effect) => super::platform_requests::run(self, effect),
            Effect::Quit => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| tx.quit()),
            Effect::ToggleFullScreen => {
                self.handle
                    .update(|_: &mut LiveApp, tx: &mut Tx| tx.toggle_full_screen());
            },
            Effect::RevealLogs => self.spawn(async move {
                Event::LogsRevealed(super::app_commands::reveal_logs(&s.paths))
            }),
            Effect::WakeToasts(after) => self.spawn(super::toasts::wake(after)),
            Effect::ForgetCopied(key) => self.spawn(async move {
                tokio::time::sleep(COPIED_FOR).await;
                Event::CopiedElapsed(key)
            }),
            Effect::TickThinking => self.spawn(async move {
                tokio::time::sleep(THINKING_TICK).await;
                Event::ThinkingTicked
            }),
            Effect::Kept(effect) => super::artifact::kept::run_effect(self, effect.0),
            Effect::RevealRow(key) => self.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                tx.scroll_center_in(systemprompt_ui_views::transcript::TRANSCRIPT_KEY, key);
            }),
        }
    }
}
