//! The tokio side of a local session's record on the instance:
//!
//! the device's sessions started once the engine and the accounts exist,
//! admission read again when the window asks (a sign-in, a sign-out, an applied
//! sync), one `SessionPublishing` held per attached session and each one's
//! state posted to the window as it changes.
//!
//! Controls from the instance are applied by core straight to the engine.

use std::collections::HashMap;
use std::path::PathBuf;

use systemprompt_device::accounts::Accounts;
use systemprompt_device::client::{ClientError, with_jwt};
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_engine::config::{Layout, Loaded, Paths};
use systemprompt_engine::prompt::DEFAULT_AGENT;
use systemprompt_engine::run::{Engine, EngineError};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::device_sessions::{
    DeviceSessionError, DeviceSessions, DeviceSessionsParts, LocalSession, SessionPublishing,
};
use systemprompt_identifiers::AgentName;
use systemprompt_identifiers::error::IdValidationError;
use systemprompt_models::sessions::ExecutionMode;
use systemprompt_traits::CancellationToken;
use tokio::sync::Mutex;

use super::Event;
use super::publishing::{PublishingEffect, PublishingEvent};
use super::runner::ServiceLink;

// Why: this host never confines its engine (no `Engine::confine`), so its
// sessions run unrestricted.
const LOCAL_MODE: ExecutionMode = ExecutionMode::Unrestricted;

#[derive(Debug, thiserror::Error)]
pub enum PublishingError {
    #[error(transparent)]
    Device(#[from] DeviceSessionError),
    #[error("the session could not be read: {0}")]
    Engine(#[from] EngineError),
    #[error("the session's agent has no usable name: {0}")]
    Agent(#[from] IdValidationError),
    #[error("the instance could not say whether it admits device sessions: {0}")]
    Instance(#[from] ClientError),
}

#[derive(Default)]
struct Held {
    account: Option<AccountId>,
    sessions: Option<DeviceSessions>,
    attached: HashMap<SessionId, SessionPublishing>,
}

impl Held {
    fn clear(&mut self) {
        self.attached.clear();
        self.sessions = None;
    }
}

systemprompt_ui_views::components::opaque_debug!(DevicePublishing);

pub struct DevicePublishing {
    parts: DeviceSessionsParts,
    config: (Paths, Layout),
    held: Mutex<Held>,
}

impl DevicePublishing {
    #[must_use]
    pub fn new(
        engine: Engine,
        accounts: Accounts,
        dir: PathBuf,
        cancel: CancellationToken,
        config: (Paths, Layout),
    ) -> Self {
        Self {
            parts: DeviceSessionsParts {
                engine,
                accounts,
                dir,
                cancel,
            },
            config,
            held: Mutex::new(Held::default()),
        }
    }

    async fn evaluate(&self) -> Result<bool, PublishingError> {
        let mut held = self.held.lock().await;
        let active = self.parts.accounts.active_id();
        if held.account != active {
            held.clear();
            held.account = active;
        }
        if held.sessions.is_some() {
            let admits = self.admits().await.unwrap_or_else(|error| {
                tracing::warn!(%error, "admission could not be read again; publishing goes on");
                true
            });
            if !admits {
                held.clear();
            }
        } else {
            held.sessions = DeviceSessions::start(self.parts.clone()).await?;
        }
        Ok(held.sessions.is_some())
    }

    // Why: a held DeviceSessions already consumes the device's controls, so
    // admission is read from the profile alone; a second start would run a
    // second consumer over the same cursor.
    async fn admits(&self) -> Result<bool, PublishingError> {
        let accounts = &self.parts.accounts;
        let Some(account) = accounts.active_id() else {
            return Ok(false);
        };
        let client = accounts
            .client(&account)
            .map_err(DeviceSessionError::from)?;
        let credentials = accounts.credentials(&account);
        let client = &client;
        let profile = with_jwt(&*credentials, move |jwt| async move {
            client.profile(&jwt).await
        })
        .await?;
        Ok(profile.device_sessions)
    }

    async fn local(&self, id: &SessionId) -> Result<Option<LocalSession>, PublishingError> {
        let Some(session) = self.parts.engine.get(id).await? else {
            return Ok(None);
        };
        let (paths, layout) = &self.config;
        let named = session.agent.filter(|name| !name.trim().is_empty());
        let agent = named.unwrap_or_else(|| {
            Loaded::load(paths, layout, &session.directory, Vec::new())
                .ok()
                .and_then(|loaded| loaded.default_agent().map(|agent| agent.name.clone()))
                .unwrap_or_else(|| DEFAULT_AGENT.to_owned())
        });
        Ok(Some(LocalSession {
            session_id: session.id,
            directory: session.directory,
            mode: LOCAL_MODE,
            agent: AgentName::try_new(agent)?,
        }))
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "the lock serialises attaches across their awaits, so one session is never attached twice"
    )]
    async fn attach(
        &self,
        link: &'static ServiceLink,
        id: SessionId,
    ) -> Result<(), PublishingError> {
        let mut held = self.held.lock().await;
        if let Some(publishing) = held.attached.get(&id) {
            let state = *publishing.state().borrow();
            link.post(Event::Publishing(PublishingEvent::State { id, state }));
            return Ok(());
        }
        let Some(sessions) = held.sessions.as_ref() else {
            return Ok(());
        };
        let Some(local) = self.local(&id).await? else {
            return Ok(());
        };
        let publishing = sessions.attach(local).await?;
        let mut states = publishing.state();
        held.attached.insert(id.clone(), publishing);
        link.runtime.spawn(async move {
            loop {
                let state = *states.borrow_and_update();
                link.post(Event::Publishing(PublishingEvent::State {
                    id: id.clone(),
                    state,
                }));
                if states.changed().await.is_err() {
                    break;
                }
            }
        });
        Ok(())
    }

    async fn detach(&self, id: &SessionId) {
        self.held.lock().await.attached.remove(id);
    }
}

pub fn run(link: &'static ServiceLink, effect: PublishingEffect) {
    let publishing = &link.services.publishing;
    link.runtime.spawn(async move {
        match effect {
            PublishingEffect::Evaluate => {
                let admitted = publishing.evaluate().await.unwrap_or_else(|error| {
                    tracing::warn!(%error, "whether the instance admits device sessions is unknown");
                    false
                });
                link.post(Event::Publishing(PublishingEvent::Admitted(admitted)));
            },
            PublishingEffect::Attach(id) => {
                if let Err(error) = publishing.attach(link, id.clone()).await {
                    tracing::warn!(%error, session = %id, "the session is not published");
                }
            },
            PublishingEffect::Detach(id) => publishing.detach(&id).await,
        }
    });
}
