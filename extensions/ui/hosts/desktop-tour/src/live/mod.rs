//! The live window's tour (NF-39, `--tour live`):
//!
//! the services built as `launch::open` builds them, on a data root a scripted
//! copy signed in (`harness login --stdin --data-root`), with no window, tray
//! or single instance.
//!
//! What the services report (the account, the sync, what the instance admits,
//! the project's sessions and the models) is read once; each scene replays it
//! through the live reducer, adds the part the services cannot produce without
//! a model (a reply mid-stream, an approval asked), and its element tree is
//! held to the native bar's rules in every scheme and motion of the brand.

mod error;
mod hold;
mod pages;
pub mod pictures;
mod reading;
mod states;
mod states_inbox;
mod states_section;
mod states_session;
#[cfg(test)]
mod states_tests;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use pages::{
    brain_off, brain_page, drive_page, governance_alone, governance_page, menu_bar,
    notifications_page, settings_page,
};
use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::SyncStatus;
use systemprompt_engine::run::{CallId, EngineEvent, PermissionAsk, PermissionId, RunStatus};
use systemprompt_engine::store::{Change, IdClock, MessageId, SessionId};
use systemprompt_models::session::run::ModelSpec;
use systemprompt_models::session::{AssistantMessage, Part, PartBody, Session, UserMessage};
use systemprompt_ui_desktop::live::effect::{Listed, Loaded};
use systemprompt_ui_desktop::live::{Clock, Event, LiveApp, Start, intents};
use systemprompt_ui_screens::build::destinations::DestinationsModel;
use systemprompt_ui_tour::cell::{Cell, Motion, SizeClass};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::frame::FrameIntent;

pub use error::SceneError;
pub use hold::{hold, hold_scenes};
pub use reading::observe;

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
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    pub name: &'static str,
    pub build: fn(&Observed) -> Result<LiveApp, SceneError>,
}

pub const SCENES: &[Scene] = &[
    Scene {
        name: "home",
        build: home,
    },
    Scene {
        name: "mid-reply",
        build: replying,
    },
    Scene {
        name: "model picker",
        build: picker,
    },
    Scene {
        name: "approval",
        build: approval,
    },
    Scene {
        name: "sign-in",
        build: sign_in,
    },
    Scene {
        name: "settings",
        build: settings_page,
    },
    Scene {
        name: "notifications",
        build: notifications_page,
    },
    Scene {
        name: "brain",
        build: brain_page,
    },
    Scene {
        name: "governance",
        build: governance_page,
    },
    Scene {
        name: "drive",
        build: drive_page,
    },
    Scene {
        name: "brain off",
        build: brain_off,
    },
    Scene {
        name: "governance without a session",
        build: governance_alone,
    },
    Scene {
        name: "menu bar",
        build: menu_bar,
    },
];

// Why: 2026-12-01 13:00 UTC; the tour runs under TZ=UTC (scripts/ui/tour.sh).
const TOUR_NOW: i64 = 1_796_130_000;

fn tour_clock() -> Clock {
    chrono::DateTime::from_timestamp(TOUR_NOW, 0).map_or(Clock::System, Clock::Pinned)
}

fn start(o: &Observed, accounts: AccountsSnapshot) -> LiveApp {
    LiveApp::new(Start {
        accounts,
        project: Some(o.project.clone()),
        default_instance: o.default_instance.clone(),
        clock: tour_clock(),
        ..Start::default()
    })
}

pub(super) fn settled(mut app: LiveApp) -> LiveApp {
    // Why: discard-ok: each scene is the state as read; what the window
    // would ask the services for next is not carried out.
    let _queued = app.take_effects();
    app
}

pub(super) fn signed_in(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = start(o, o.accounts.clone());
    if app.gate.is_some() {
        return Err(SceneError::NotSignedIn);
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

fn opened(o: &Observed, permissions: Vec<PermissionAsk>) -> Result<LiveApp, SceneError> {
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
    app.on(Event::Loaded {
        id: id.clone(),
        result: Ok(loaded),
    });
    if app.current() != Some(&id) {
        return Err(SceneError::NotOpened(id));
    }
    Ok(settled(app))
}

fn model_id(o: &Observed) -> &str {
    o.models.first().map_or(FALLBACK_MODEL, |m| m.id.as_str())
}

fn home(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    Ok(settled(app))
}

// Why: a prompt, the start of its answer and the run still going, as the
// store and the engine report them while a reply streams in.
fn replying(o: &Observed) -> Result<LiveApp, SceneError> {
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

fn picker(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    intents::composer(&mut app, ComposerIntent::PickModel);
    if !app.picker.is_open() {
        return Err(SceneError::Unmet("the model picker did not open"));
    }
    Ok(settled(app))
}

fn ask(id: &SessionId) -> Result<PermissionAsk, SceneError> {
    Ok(PermissionAsk {
        id: PermissionId::parse(&format!("per_{:026x}", 1))?,
        session: id.clone(),
        call_id: CallId::try_new("call_tour".to_owned())?,
        tool: "bash".to_owned(),
        permission: "bash".to_owned(),
        patterns: vec!["git push".to_owned()],
        always: Vec::new(),
        title: "Run git push".to_owned(),
        // JSON: the engine's permission ask carries the tool call's payloads
        // untyped; the tour's sample call has none.
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
        target: None,
    })
}

fn approval(o: &Observed) -> Result<LiveApp, SceneError> {
    let app = opened(o, vec![ask(&o.session.id)?])?;
    if app.dock.head().is_none() {
        return Err(SceneError::Unmet("the approval did not reach the dock"));
    }
    Ok(app)
}

// Why: the first run's gate, before any account is saved.
fn sign_in(o: &Observed) -> Result<LiveApp, SceneError> {
    let app = start(o, AccountsSnapshot::default());
    if app.gate.is_none() {
        return Err(SceneError::Unmet("the sign-in gate did not show"));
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
