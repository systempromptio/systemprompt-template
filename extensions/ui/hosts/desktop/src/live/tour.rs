//! The live window's tour (NF-39, `--tour live`): the services built as
//! `launch::open` builds them, on a data root a scripted copy signed in
//! (`harness login --stdin --data-root`), with no window, tray or single
//! instance. What the services report (the account, the sync, what the
//! instance admits, the project's sessions and the models) is read once;
//! each scene replays it through the live reducer, adds the part the
//! services cannot produce without a model (a reply mid-stream, an approval
//! asked), and its element tree is held to the native bar's rules in every
//! scheme and motion of the brand.

use std::path::PathBuf;

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::run::{
    CallId, EngineEvent, ModelSpec, PermissionAsk, PermissionId, RunStatus,
};
use systemprompt_engine::store::{
    AssistantMessage, Change, IdClock, MessageId, Part, PartBody, Session, SessionId,
    UserMessage,
};
use systemprompt_harness::client::screen::brain::Availability;
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_harness::members::brain::{BrainFeed, BrainStatus};
use systemprompt_ui_tour::cell::{self, Cell, Motion, SizeClass};
use systemprompt_ui_tour::{capture, native};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::DestinationView;

use super::destinations::brain::BrainEvent;
use super::destinations::{brain, governance};
use super::effect::{Listed, Loaded};
use super::prefs::FIRST_SIZE;
use super::{Event, LiveApp, Start, intents, view, work};

pub use super::tour_reading::observe;
use super::tour_reading::NOT_SIGNED_IN;

#[cfg(test)]
#[path = "tour_tests.rs"]
mod tests;

const FALLBACK_MODEL: &str = "claude-sonnet";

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
    Scene { name: "settings", build: settings_page },
    Scene { name: "notifications", build: notifications_page },
    Scene { name: "brain", build: brain_page },
    Scene { name: "governance", build: governance_page },
    Scene { name: "drive", build: drive_page },
    Scene { name: "brain off", build: brain_off },
    Scene { name: "governance without a session", build: governance_alone },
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
        // JSON: the engine's permission ask carries the tool call's payloads
        // untyped; the tour's sample call has none.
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

// Why: a destination opened in the working pane as the sidebar opens it;
// one the instance does not admit stays shut, and the scene says so.
fn destination(o: &Observed, view: DestinationView) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    work::open_destination(&mut app, view);
    if !work::shows(&app, view) {
        return Err(format!("the instance does not admit {}", work::id_of(view)));
    }
    Ok(settled(app))
}

fn settings_page(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    app.open_settings(None);
    if !app.settings_open() {
        return Err("Settings did not open".to_owned());
    }
    Ok(settled(app))
}

fn notifications_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Inbox)
}

fn brain_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Brain)
}

fn governance_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Governance)
}

fn drive_page(o: &Observed) -> Result<LiveApp, String> {
    destination(o, DestinationView::Drive)
}

// Why: a destination the instance admits but refuses to open, here a Brain
// switched off: the sidebar lists it disabled with its reason and the
// working pane, opened on it, says why.
fn brain_off(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    if !brain::admitted(&app) {
        return Err(format!("the instance does not admit {}", brain::ID));
    }
    let feed = BrainFeed { status: BrainStatus::Disabled, ..app.brain.feed };
    app.on(Event::Brain(BrainEvent::Feed(feed)));
    if app.brain.availability(true) != Availability::Disabled {
        return Err("the Brain did not read as switched off".to_owned());
    }
    work::open_destination(&mut app, DestinationView::Brain);
    Ok(settled(app))
}

// Why: Governance opened from home, where no session is open, so the page
// has no session's rules to show.
fn governance_alone(o: &Observed) -> Result<LiveApp, String> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    work::open_destination(&mut app, DestinationView::Governance);
    if !governance::is_open(&app) {
        return Err(format!("the instance does not admit {}", governance::ID));
    }
    if app.current().is_some() || app.governance.session.is_some() {
        return Err("a session is open".to_owned());
    }
    Ok(settled(app))
}

// Why: the first run's gate, before any account is saved.
fn sign_in(o: &Observed) -> Result<LiveApp, String> {
    let app = start(o, AccountsSnapshot::default());
    if app.gate.is_none() {
        return Err("the sign-in gate did not show".to_owned());
    }
    Ok(settled(app))
}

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

// Why: Every scene in every cell held to the native bar; what breaks it, named
// by scene and cell. Empty when everything holds.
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

