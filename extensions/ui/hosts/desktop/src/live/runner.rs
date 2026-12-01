//! The bridge between the window and the tokio side. The window's state
//! queues [`Effect`]s; [`settle`] hands them to the runtime, and every
//! result, store change, engine event and account or sync change comes
//! back through Rune's `AppHandle::update`, which applies it on the UI
//! thread and wakes the window. Feeds are drained in batches at most once a
//! frame, so a streaming reply costs one update per frame, not one per
//! token.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use rune::FileDialogOptions;
use systemprompt_engine::run::{EngineError, PromptInput};
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::theme::rune::{AppHandle, Tx};
use systemprompt_ui_views::composer::INPUT_KEY;
use tokio::runtime::Handle;
use tokio::sync::broadcast::{self, error::RecvError, error::TryRecvError};
use tokio::sync::watch;

use super::destinations::{brain, drive, governance, notifications};
use super::{rules, sync_wait};
use super::effect::{Loaded, Outgoing};
use super::listing::{discover, list};
use super::services::Services;
use super::{Effect, Event, LiveApp};

const FRAME: Duration = Duration::from_millis(16);
const CHOOSE_PROJECT: &str = "Choose a folder";

pub struct ServiceLink {
    pub services: Services,
    runtime: Handle,
    handle: AppHandle<LiveApp>,
}

static LINK: OnceLock<ServiceLink> = OnceLock::new();

pub fn connect(services: Services, runtime: Handle, handle: AppHandle<LiveApp>) -> Result<&'static ServiceLink, String> {
    LINK.set(ServiceLink {
        services,
        runtime,
        handle,
    })
    .map_err(|_| "the live app was connected twice".to_owned())?;
    LINK.get().ok_or_else(|| "the live app is not connected".to_owned())
}

#[must_use]
pub fn link() -> Option<&'static ServiceLink> {
    LINK.get()
}

// Why: run after every handler and every arrival, so an effect never waits
// for the next input.
pub fn settle(app: &mut LiveApp) {
    let effects = app.take_effects();
    if let Some(link) = link() {
        for effect in effects {
            link.run(effect);
        }
    }
}

async fn load(s: &Services, id: &SessionId) -> Result<Loaded, EngineError> {
    let session = s.engine.get(id).await?;
    let messages = s.engine.messages(id).await?;
    Ok(Loaded {
        session,
        messages,
        permissions: s.engine.pending_permissions(),
        questions: s.engine.pending_questions(),
        status: s.engine.status(id),
    })
}

fn prompt(id: SessionId, directory: PathBuf, outgoing: Outgoing) -> PromptInput {
    let Outgoing { submission, model } = outgoing;
    PromptInput {
        session_id: id,
        directory,
        text: submission.text,
        attachments: submission.attachments,
        agent: None,
        model,
        delivery: submission.delivery,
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

    pub fn run(&'static self, effect: Effect) {
        tracing::debug!(effect = ?std::mem::discriminant(&effect), "an effect leaves the window");
        let s = &self.services;
        match effect {
            Effect::Notifications(effect) => {
                self.spawn(notifications::run(s.notifications.clone(), effect));
            },
            Effect::Brain(effect) => self.spawn(brain::run(s.brain.clone(), effect)),
            Effect::Governance(effect) => self.spawn(async move {
                governance::run(&s.governance, &s.layout, &s.paths.engine(), effect)
            }),
            Effect::Drive(effect) => self.spawn(drive::run(s.drive.clone(), s.drive_settings.clone(), effect)),
            Effect::Rules(effect) => self.spawn(async move { rules::run(&s.layout, &s.paths.engine(), effect) }),
            Effect::SyncWait(round) => self.spawn(async move {
                tokio::time::sleep(sync_wait::BOUND).await;
                Event::SyncWaitElapsed(round)
            }),
            Effect::Probe(address) => self.spawn(async move {
                let result = s.accounts.probe(&address).await;
                let offer = discover(s, &address).await;
                Event::Probed {
                    address,
                    result,
                    offer,
                }
            }),
            Effect::Discover(address) => {
                self.spawn(async move { Event::Discovered(discover(s, &address).await) });
            },
            Effect::SyncNow => s.sync.sync_now(),
            Effect::SignIn(url) => self.spawn(async move {
                Event::SignInEnded(s.accounts.sign_in_browser(&url, true).outcome().await)
            }),
            Effect::CancelSignIn => s.accounts.cancel_sign_in(),
            Effect::Trust { account, key } => self.spawn(async move {
                Event::Trusted(s.accounts.trust(&account, &key).map_err(|e| e.to_string()))
            }),
            Effect::ListSessions(directory) => {
                self.spawn(async move { Event::Sessions(list(s, &directory).await) });
            },
            Effect::Load(id) => self.spawn(async move {
                let result = load(s, &id).await.map_err(|e| e.to_string());
                Event::Loaded { id, result }
            }),
            // Why: a dialog is asked for through the window's own `Tx`, and
            // its answer comes back as an event like any other.
            Effect::ChooseProject => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                let options = FileDialogOptions {
                    title: CHOOSE_PROJECT.to_owned(),
                    ..FileDialogOptions::default()
                };
                tx.open_folder(options, |app: &mut LiveApp, result, _: &mut Tx| {
                    app.on(Event::ProjectChosen(result.map_err(|e| e.to_string())));
                    settle(app);
                });
            }),
            Effect::ChooseDriveFolder => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                let options = FileDialogOptions {
                    title: drive::CHOOSE_FOLDER.to_owned(),
                    ..FileDialogOptions::default()
                };
                tx.open_folder(options, |app: &mut LiveApp, result, _: &mut Tx| {
                    app.on(Event::Drive(drive::DriveEvent::FolderChosen(drive::folder_chosen(result))));
                    settle(app);
                });
            }),
            Effect::FocusInput => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
                tx.focus_when_shown(INPUT_KEY, false);
            }),
            Effect::LoadModels => self.spawn(async move { Event::Models(s.engine.models()) }),
            Effect::Start { directory, outgoing } => self.spawn(async move {
                let session = match s.engine.create(&directory).await {
                    Ok(session) => session,
                    Err(e) => return Event::Started(Err(e.to_string())),
                };
                let id = session.id.clone();
                let directory = session.directory.clone();
                self.post(Event::Started(Ok(session)));
                let result = s.engine.prompt(prompt(id.clone(), directory, outgoing)).await;
                Event::Sent {
                    id,
                    result: result.map(drop).map_err(|e| e.to_string()),
                }
            }),
            Effect::Send { id, directory, outgoing } => self.spawn(async move {
                let result = s.engine.prompt(prompt(id.clone(), directory, outgoing)).await;
                Event::Sent {
                    id,
                    result: result.map(drop).map_err(|e| e.to_string()),
                }
            }),
            Effect::Abort(id) => {
                // Why: discard-ok: false only says no run was going; the composer is idle either way.
                let _idle = s.engine.abort(&id);
            },
            Effect::Reply { call, permission, reply } => {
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
                let result = s.engine.compact(&id).await.map_err(|e| e.to_string());
                Event::Compacted { id, result }
            }),
            Effect::Delete(id) => self.spawn(async move {
                let result = s.engine.delete(&id).await.map_err(|e| e.to_string());
                Event::Deleted { id, result }
            }),
            Effect::SignOut(id) => {
                let result = s.accounts.sign_out(&id).map_err(|e| e.to_string());
                self.post(Event::SignedOut(result));
            },
            Effect::SavePrefs(prefs) => self.spawn(async move {
                let path = s.paths.window_file();
                let written = tokio::task::spawn_blocking(move || prefs.save(&path)).await;
                Event::PrefsSaved(match written {
                    Ok(result) => result.map_err(|e| e.to_string()),
                    Err(e) => Err(e.to_string()),
                })
            }),
            Effect::Copy(text) => self.handle.update(move |_: &mut LiveApp, tx: &mut Tx| {
                tx.copy(text);
            }),
            Effect::Quit => self.handle.update(|_: &mut LiveApp, tx: &mut Tx| tx.quit()),
            Effect::WakeToasts(after) => self.spawn(async move {
                tokio::time::sleep(after).await;
                Event::ToastsDue
            }),
        }
    }

    // Why: the five feeds the window follows for its whole life.
    pub fn follow(&'static self) {
        let s = &self.services;
        self.watched(s.accounts.subscribe(), Event::Accounts);
        self.watched(s.sync.subscribe(), Event::Sync);
        let mut enabled = s.enablement.subscribe();
        self.runtime.spawn(async move {
            loop {
                let listed: Option<Vec<String>> = {
                    let current = enabled.borrow_and_update();
                    current
                        .as_ref()
                        .map(|set| set.iter().map(|id| id.as_str().to_owned()).collect())
                };
                self.post(Event::Enabled(listed));
                if enabled.changed().await.is_err() {
                    break;
                }
            }
        });
        self.watched(s.notifications.subscribe(), |held| {
            Event::Notifications(notifications::NoticeEvent::Inbox(held))
        });
        self.watched(s.brain.subscribe(), |held| Event::Brain(brain::BrainEvent::Feed(held)));
        self.watched(s.drive.sync().subscribe(), |held| Event::Drive(drive::DriveEvent::Sync(held)));
        self.batched(s.store.subscribe(), Event::Changes);
        self.batched(s.engine.subscribe(), Event::Engine);
    }

    fn watched<T: Clone + Send + Sync + 'static>(&'static self, mut feed: watch::Receiver<T>, wrap: fn(T) -> Event) {
        self.runtime.spawn(async move {
            loop {
                self.post(wrap(feed.borrow_and_update().clone()));
                if feed.changed().await.is_err() {
                    break;
                }
            }
        });
    }

    fn batched<T: Clone + Send + 'static>(&'static self, mut feed: broadcast::Receiver<T>, wrap: fn(Vec<T>) -> Event) {
        self.runtime.spawn(async move {
            loop {
                let first = match feed.recv().await {
                    Ok(item) => item,
                    Err(RecvError::Lagged(_)) => {
                        self.post(Event::Lagged);
                        continue;
                    },
                    Err(RecvError::Closed) => break,
                };
                let mut batch = vec![first];
                loop {
                    match feed.try_recv() {
                        Ok(item) => batch.push(item),
                        Err(TryRecvError::Lagged(_)) => self.post(Event::Lagged),
                        Err(TryRecvError::Empty | TryRecvError::Closed) => break,
                    }
                }
                self.post(wrap(batch));
                tokio::time::sleep(FRAME).await;
            }
        });
    }
}
