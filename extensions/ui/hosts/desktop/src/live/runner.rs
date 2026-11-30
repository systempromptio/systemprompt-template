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

use systemprompt_engine::run::{EngineError, PromptInput};
use systemprompt_engine::store::SessionId;
use systemprompt_ui_views::components::theme::rune::{AppHandle, Tx};
use tokio::runtime::Handle;
use tokio::sync::broadcast::{self, error::RecvError, error::TryRecvError};

use super::effect::{Loaded, Outgoing};
use super::services::Services;
use super::{Effect, Event, LiveApp};

const FRAME: Duration = Duration::from_millis(16);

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

impl Link {
    pub fn post(&'static self, event: Event) {
        self.handle.update(move |s: &mut LiveApp, _: &mut Tx| {
            s.on(event);
            settle(s);
        });
    }

    fn spawn(&'static self, job: impl Future<Output = Event> + Send + 'static) {
        self.runtime.spawn(async move { self.post(job.await) });
    }

    pub fn run(&'static self, effect: Effect) {
        let s = &self.services;
        match effect {
            Effect::Probe(address) => self.spawn(async move {
                let result = s.accounts.probe(&address).await;
                Event::Probed { address, result }
            }),
            Effect::SignIn(url) => self.spawn(async move {
                Event::SignInEnded(s.accounts.sign_in_browser(&url, true).outcome().await)
            }),
            Effect::CancelSignIn => s.accounts.cancel_sign_in(),
            Effect::Trust { account, key } => self.spawn(async move {
                Event::Trusted(s.accounts.trust(&account, &key).map_err(|e| e.to_string()))
            }),
            Effect::ListSessions(directory) => self.spawn(async move {
                Event::Sessions(s.engine.list(&directory).await.map_err(|e| e.to_string()))
            }),
            Effect::Load(id) => self.spawn(async move {
                let result = load(s, &id).await.map_err(|e| e.to_string());
                Event::Loaded { id, result }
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
            // Why: false only says no run was going; the composer is idle
            // either way.
            Effect::Abort(id) => {
                s.engine.abort(&id);
            },
            Effect::Reply { call, permission, reply } => {
                let accepted = s.engine.reply_permission(&permission, reply);
                self.post(Event::Replied { call, accepted });
            },
        }
    }

    // Why: the four feeds the window follows for its whole life.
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
