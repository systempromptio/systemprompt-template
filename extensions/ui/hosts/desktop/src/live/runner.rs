//! The bridge between the window and the tokio side. The window's state
//! queues [`Effect`]s; [`settle`] hands them to the runtime, and every
//! result, store change, engine event and account or sync change comes
//! back through Rune's `AppHandle::update`, which applies it on the UI
//! thread and wakes the window. Feeds are drained in batches at most once a
//! frame, so a streaming reply costs one update per frame, not one per
//! token.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use rune::FileDialogOptions;
use systemprompt_device::client::SpClient;
use systemprompt_engine::run::{EngineError, PromptInput};
use systemprompt_engine::store::{SessionId, StoreError};
use systemprompt_harness::client::screen::destinations::{DestinationsModel, destinations_model};
use systemprompt_ui_views::components::theme::rune::{AppHandle, Tx};
use systemprompt_ui_views::composer::INPUT_KEY;
use tokio::runtime::Handle;
use tokio::sync::broadcast::{self, error::RecvError, error::TryRecvError};

use super::destinations::notifications;
use super::effect::{Listed, Loaded, Outgoing};
use super::services::Services;
use super::{Effect, Event, LiveApp};

const FRAME: Duration = Duration::from_millis(16);
const CHOOSE_PROJECT: &str = "Choose a folder";

pub struct Link {
    pub services: Services,
    runtime: Handle,
    handle: AppHandle<LiveApp>,
}

static LINK: OnceLock<Link> = OnceLock::new();

pub fn connect(services: Services, runtime: Handle, handle: AppHandle<LiveApp>) -> Result<&'static Link, String> {
    LINK.set(Link {
        services,
        runtime,
        handle,
    })
    .map_err(|_| "the live app was connected twice".to_owned())?;
    LINK.get().ok_or_else(|| "the live app is not connected".to_owned())
}

#[must_use]
pub fn link() -> Option<&'static Link> {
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

// Why: the roots the engine lists, and each one's subagent sessions read
// from the store off the runtime's threads.
async fn list(s: &Services, directory: &Path) -> Result<Listed, String> {
    let roots = s.engine.list(directory).await.map_err(|e| e.to_string())?;
    let store = s.store.clone();
    let parents: Vec<SessionId> = roots.iter().map(|root| root.id.clone()).collect();
    let children = tokio::task::spawn_blocking(move || {
        let mut all = Vec::new();
        for parent in &parents {
            all.extend(store.child_sessions(parent)?);
        }
        Ok::<_, StoreError>(all)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    Ok(Listed { roots, children })
}

// Why: what an address's discovery says it admits, read as destinations;
// an address that answers nothing states nothing.
async fn discover(s: &Services, address: &str) -> DestinationsModel {
    let Ok(client) = SpClient::new(address, s.http.clone()) else {
        return DestinationsModel::unstated();
    };
    client.probe().await.ok().map_or_else(DestinationsModel::unstated, |found| {
        destinations_model(found.discovery.harness.as_ref(), None)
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

impl Link {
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
        }
    }

    // Why: the five feeds the window follows for its whole life.
    pub fn follow(&'static self) {
        let s = &self.services;
        let mut accounts = s.accounts.subscribe();
        self.runtime.spawn(async move {
            loop {
                let snapshot = accounts.borrow_and_update().clone();
                self.post(Event::Accounts(snapshot));
                if accounts.changed().await.is_err() {
                    break;
                }
            }
        });
        let mut sync = s.sync.subscribe();
        self.runtime.spawn(async move {
            loop {
                let status = sync.borrow_and_update().clone();
                self.post(Event::Sync(status));
                if sync.changed().await.is_err() {
                    break;
                }
            }
        });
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
        let mut inbox = s.notifications.subscribe();
        self.runtime.spawn(async move {
            loop {
                let held = inbox.borrow_and_update().clone();
                self.post(Event::Notifications(notifications::NoticeEvent::Inbox(held)));
                if inbox.changed().await.is_err() {
                    break;
                }
            }
        });
        self.batched(s.store.subscribe(), Event::Changes);
        self.batched(s.engine.subscribe(), Event::Engine);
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
