//! The live window's tour (NF-39, `--tour live`): the services built as
//! `launch::open` builds them, on a data root a scripted copy signed in
//! (`harness login --stdin --data-root`), with no window, tray or single
//! instance. What the services report (the account, the sync, what the
//! instance admits, the project's sessions and the models) is read once;
//! each scene replays it through the live reducer, adds the part the
//! services cannot produce without a model (a reply mid-stream, an approval
//! asked), and its element tree is held to the native bar's rules in every
//! scheme and motion of the brand.

use std::path::{Path, PathBuf};
use std::time::Duration;

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::client::SpClient;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::run::{
    CallId, EngineEvent, ModelSpec, PermissionAsk, PermissionId, RunStatus,
};
use systemprompt_engine::store::{
    AssistantMessage, Change, IdClock, MessageId, Part, PartBody, Session, SessionId, StoreError,
    UserMessage,
};
use systemprompt_harness::client::screen::destinations::{DestinationsModel, destinations_model};
use systemprompt_ui_tour::cell::{self, Cell, Motion, SizeClass};
use systemprompt_ui_tour::{capture, native};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::frame::FrameIntent;

use super::effect::{Listed, Loaded};
use super::paths::LivePaths;
use super::prefs::FIRST_SIZE;
use super::services::Services;
use super::{Event, LiveApp, Start, intents, view};

#[cfg(test)]
#[path = "tour_tests.rs"]
mod tests;

const SYNC_WAIT: Duration = Duration::from_secs(30);
const RUNTIME_DRAIN: Duration = Duration::from_secs(2);
const PROJECT_DIR: &str = "project";
const FALLBACK_MODEL: &str = "claude-sonnet";
const NOT_SIGNED_IN: &str = "the data root has no signed-in account: sign one in first with \
    `harness login --stdin --instance <url> --data-root <dir>`";

/// What the live services reported for the data root, read once.
#[derive(Debug, Clone)]
pub struct Observed {
    pub accounts: AccountsSnapshot,
    pub default_instance: Option<String>,
    pub project: PathBuf,
    pub sync: Option<SyncStatus>,
    pub enabled: Option<Vec<String>>,
    pub offer: DestinationsModel,
    pub listed: Listed,
    pub models: Vec<ModelSpec>,
    // Why: the session the mid-reply and approval scenes open: the
    // project's first, or one the engine created for the tour.
    pub session: Session,
}

/// One state of the live window, built from what the services reported.
pub struct Scene {
    pub name: &'static str,
    pub build: fn(&Observed) -> Result<LiveApp, String>,
}

pub const SCENES: &[Scene] = &[
    Scene { name: "home", build: home },
    Scene { name: "mid-reply", build: replying },
    Scene { name: "model picker", build: picker },
    Scene { name: "approval", build: approval },
    Scene { name: "sign-in", build: sign_in },
];

fn start(o: &Observed, accounts: AccountsSnapshot) -> LiveApp {
    LiveApp::new(Start {
        accounts,
        project: Some(o.project.clone()),
        default_instance: o.default_instance.clone(),
        ..Start::default()
    })
}

fn settled(mut app: LiveApp) -> LiveApp {
    // Why: discard-ok: each scene is the state as read; what the window
    // would ask the services for next is not carried out.
    let _queued = app.take_effects();
    app
}

fn signed_in(o: &Observed) -> Result<LiveApp, String> {
    let mut app = start(o, o.accounts.clone());
    if app.gate.is_some() {
        return Err(NOT_SIGNED_IN.to_owned());
    }
    if let Some(status) = &o.sync {
        app.on(Event::Sync(status.clone()));
    }
    app.on(Event::Enabled(o.enabled.clone()));
    app.on(Event::Discovered(o.offer.clone()));
    app.on(Event::Sessions(Ok(o.listed.clone())));
    app.on(Event::Models(o.models.clone()));
    Ok(settled(app))
}

fn opened(o: &Observed, permissions: Vec<PermissionAsk>) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    let id = o.session.id.clone();
    intents::frame(&mut app, FrameIntent::SelectSession(id.clone()));
    let loaded = Loaded {
        session: Some(o.session.clone()),
        messages: Vec::new(),
        permissions,
        questions: Vec::new(),
        status: RunStatus::Busy,
    };
    app.on(Event::Loaded { id: id.clone(), result: Ok(loaded) });
    if app.current() != Some(&id) {
        return Err(format!("the session {} did not open", id.as_str()));
    }
    Ok(settled(app))
}

fn model_id(o: &Observed) -> &str {
    o.models.first().map_or(FALLBACK_MODEL, |m| m.id.as_str())
}

fn home(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    Ok(settled(app))
}

// Why: a prompt, the start of its answer and the run still going, as the
// store and the engine report them while a reply streams in.
fn replying(o: &Observed) -> Result<LiveApp, String> {
    let mut app = opened(o, Vec::new())?;
    let id = o.session.id.clone();
    let model = model_id(o);
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, id.clone(), "build", model);
    let reply = AssistantMessage::new(&clock, id.clone(), user.id.clone(), "build", model);
    let part = |message: &MessageId, text: &str| {
        let body = PartBody::Text {
            text: text.to_owned(),
            synthetic: false,
        };
        Change::PartUpdated(Part::new(&clock, id.clone(), message.clone(), body))
    };
    let asked = part(&user.id, "Explain this project");
    let answered = part(&reply.id, "This project is");
    app.on(Event::Changes(vec![
        Change::MessageUpdated(user.into()),
        asked,
        Change::MessageUpdated(reply.into()),
        answered,
    ]));
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: id,
        status: RunStatus::Busy,
    }]));
    Ok(settled(app))
}

fn picker(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    intents::composer(&mut app, ComposerIntent::PickModel);
    if !app.picker.is_open() {
        return Err("the model picker did not open".to_owned());
    }
    Ok(settled(app))
}

fn ask(id: &SessionId) -> Result<PermissionAsk, String> {
    Ok(PermissionAsk {
        id: PermissionId::parse(&format!("per_{:026x}", 1)).map_err(|e| e.to_string())?,
        session: id.clone(),
        call_id: CallId::try_new("call_tour".to_owned()).map_err(|e| e.to_string())?,
        tool: "bash".to_owned(),
        permission: "bash".to_owned(),
        patterns: vec!["git push".to_owned()],
        always: Vec::new(),
        title: "Run git push".to_owned(),
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
    })
}

fn approval(o: &Observed) -> Result<LiveApp, String> {
    let app = opened(o, vec![ask(&o.session.id)?])?;
    if app.dock.head().is_none() {
        return Err("the approval did not reach the dock".to_owned());
    }
    Ok(app)
}

// Why: the first run's gate, before any account is saved.
fn sign_in(o: &Observed) -> Result<LiveApp, String> {
    let app = start(o, AccountsSnapshot::default());
    if app.gate.is_none() {
        return Err("the sign-in gate did not show".to_owned());
    }
    Ok(settled(app))
}

/// The brand's regular cells: both schemes, full and reduced motion.
#[must_use]
pub fn cells(brand: Embedded) -> Vec<Cell> {
    [false, true]
        .into_iter()
        .flat_map(|dark| {
            [Motion::Full, Motion::Reduced].map(|motion| Cell {
                brand,
                dark,
                motion,
                size: SizeClass::Regular,
            })
        })
        .collect()
}

/// Every scene in every cell held to the native bar; what breaks it, named
/// by scene and cell. Empty when everything holds.
#[must_use]
pub fn hold(observed: &Observed, brand: Embedded) -> Vec<String> {
    let mut broken = Vec::new();
    for scene in SCENES {
        for at in cells(brand) {
            let app = match (scene.build)(observed) {
                Ok(app) => app,
                Err(cause) => {
                    broken.push(format!("{}: {cause}", scene.name));
                    break;
                },
            };
            let viewport = cell::viewport(at.size, FIRST_SIZE);
            let mut rt = capture::start(app, view::view, at, viewport);
            let got = capture::capture(&mut rt, viewport, Vec::new());
            if let Err(cause) = native::check(&got) {
                broken.push(format!("{} ({}): {cause}", scene.name, at.describe()));
            }
        }
    }
    broken
}

// Why: core's reqwest needs a process-wide rustls provider before the first
// client is built, as the window's platform layer installs it.
fn install_tls() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // Why: discard-ok: an error says another thread installed one first.
        let _installed = rustls::crypto::ring::default_provider().install_default();
    }
}

/// Starts the live services on `data_root`, reads what they report and
/// stops them.
pub fn observe(data_root: &Path) -> Result<Observed, String> {
    install_tls();
    let identity = systemprompt_harness_brand::identity();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("the async runtime did not start: {e}"))?;
    let home = dirs::home_dir().unwrap_or_else(|| data_root.to_path_buf());
    let paths = LivePaths::under(data_root.to_path_buf(), home);
    let services = {
        let _entered = runtime.enter();
        Services::start(identity, paths).map_err(|e| e.to_string())?
    };
    let project = data_root.join(PROJECT_DIR);
    let default_instance = identity.default_instance().map(str::to_owned);
    let read = match std::fs::create_dir_all(&project) {
        Ok(()) => runtime.block_on(read(&services, project, default_instance)),
        Err(e) => Err(format!("the project {} could not be created: {e}", project.display())),
    };
    runtime.block_on(services.shutdown());
    runtime.shutdown_timeout(RUNTIME_DRAIN);
    read
}

async fn read(
    s: &Services,
    project: PathBuf,
    default_instance: Option<String>,
) -> Result<Observed, String> {
    let accounts = s.accounts.snapshot();
    if accounts.needs_sign_in() {
        return Err(NOT_SIGNED_IN.to_owned());
    }
    let address = accounts
        .accounts
        .iter()
        .find(|a| Some(&a.id) == accounts.active.as_ref())
        .map(|a| a.url.clone())
        .ok_or_else(|| NOT_SIGNED_IN.to_owned())?;
    let sync = synced(s).await;
    let enabled = {
        let feed = s.enablement.subscribe();
        let current = feed.borrow();
        current
            .as_ref()
            .map(|set| set.iter().map(|id| id.as_str().to_owned()).collect())
    };
    let offer = discover(s, &address).await;
    let mut listed = list(s, &project).await?;
    let session = if let Some(first) = listed.roots.first() {
        first.clone()
    } else {
        let created = s.engine.create(&project).await.map_err(|e| e.to_string())?;
        listed = list(s, &project).await?;
        created
    };
    Ok(Observed {
        accounts,
        default_instance,
        project,
        sync: Some(sync),
        enabled,
        offer,
        listed,
        models: s.engine.models(),
        session,
    })
}

// Why: the instance's models and servers arrive with the first sync, so the
// reading waits for it, at most SYNC_WAIT.
async fn synced(s: &Services) -> SyncStatus {
    let mut feed = s.sync.subscribe();
    s.sync.sync_now();
    let done = async {
        loop {
            if matches!(*feed.borrow_and_update(), SyncStatus::Synced { .. }) {
                break;
            }
            if feed.changed().await.is_err() {
                break;
            }
        }
    };
    // Why: discard-ok: a sync still running at the deadline leaves the
    // scenes as the window draws them before it ends.
    let _waited = tokio::time::timeout(SYNC_WAIT, done).await;
    let status = feed.borrow().clone();
    status
}

// Why: as the window's runner reads them (`runner::list`, `runner::discover`).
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

async fn discover(s: &Services, address: &str) -> DestinationsModel {
    let Ok(client) = SpClient::new(address, s.http.clone()) else {
        return DestinationsModel::unstated();
    };
    client.probe().await.ok().map_or_else(DestinationsModel::unstated, |found| {
        destinations_model(found.discovery.harness.as_ref(), None)
    })
}
