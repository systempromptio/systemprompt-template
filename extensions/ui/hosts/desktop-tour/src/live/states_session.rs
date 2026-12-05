//! The live tour's states over an open session: Governance with an allowed
//! and a denied call and with one decision open, and a finished
//! `drive_create` replayed into the session, its receipt opening the
//! document it made in the working pane.

use chrono::Utc;
use serde_json::json;
use systemprompt_engine::run::{CallId, EngineEvent, RunStatus};
use systemprompt_engine::store::{CallId as PartCallId, Change, IdClock};
use systemprompt_harness::client::screen::destinations::DestinationAdmission;
use systemprompt_harness::client::screen::governance::{
    DecisionRecord, InstanceName, Ruling, SyncLine,
};
use systemprompt_models::session::{AssistantMessage, Part, PartBody, ToolState, UserMessage};
use systemprompt_ui_desktop::live::destinations::governance::{GovernanceEvent, GovernanceRead};
use systemprompt_ui_desktop::live::destinations::{drive, governance};
use systemprompt_ui_desktop::live::effect::Loaded;
use systemprompt_ui_desktop::live::{Event, LiveApp, intents, work};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{DestinationView, WorkSubject};
use systemprompt_ui_views::governance::{self as views, GovernanceIntent, LiveLine};

use super::states::{DOCUMENT, REVISION, decode};
use super::{Observed, SceneError, settled, signed_in};

const FALLBACK_MODEL: &str = "claude-sonnet";

fn opened(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    let id = o.session.id.clone();
    intents::frame(&mut app, FrameIntent::SelectSession(id.clone()));
    let loaded = Loaded {
        session: Some(o.session.clone()),
        messages: Vec::new(),
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    };
    app.on(Event::Loaded {
        id: id.clone(),
        result: Ok(loaded),
    });
    if app.current() != Some(&id) {
        return Err(SceneError::NotOpened(id));
    }
    Ok(app)
}

fn record(
    o: &Observed,
    (call, tool, subject): (&str, &str, &str),
    ruling: Ruling,
) -> Result<DecisionRecord, SceneError> {
    Ok(DecisionRecord {
        session: o.session.id.clone(),
        call: CallId::try_new(call.to_owned())?,
        tool: tool.to_owned(),
        subject: subject.to_owned(),
        ruling,
        at: Utc::now(),
    })
}

// Why: the governor's read for the open session: one call allowed, one
// denied by the secret scan, as the e2e run's turns are ruled.
fn judged(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = opened(o)?;
    work::open_destination(&mut app, DestinationView::Governance);
    if !governance::is_open(&app) {
        return Err(SceneError::NotAdmitted(governance::ID));
    }
    let denied = Ruling::Deny {
        reason: "secret_scan: an AWS access key".to_owned(),
    };
    let decisions = vec![
        record(o, ("call_tour_read", "read", "README.md"), Ruling::Allow)?,
        record(o, ("call_tour_shell", "shell", "echo AKIA..."), denied)?,
    ];
    let read = GovernanceRead {
        layers: Vec::new(),
        decisions,
        at: Utc::now(),
    };
    app.on(Event::Governance(GovernanceEvent::Read {
        session: Some(o.session.id.clone()),
        result: Ok(read),
    }));
    Ok(app)
}

pub(super) fn governance_denial(o: &Observed) -> Result<LiveApp, SceneError> {
    judged(o).map(settled)
}

pub(super) fn governance_decision(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = judged(o)?;
    let line = LiveLine {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        instance: InstanceName::Label(String::new()),
        sync: SyncLine::NoSync,
        policy: views::PolicySource::Instance,
        scope: String::new(),
        last: None,
    };
    let model = app
        .governance
        .model(DestinationAdmission::Admitted, line, Utc::now());
    let id = model
        .decisions
        .first()
        .map(|d| d.id.clone())
        .ok_or(SceneError::Unmet("no decision was read"))?;
    governance::intent(&mut app, GovernanceIntent::OpenDecision(id));
    Ok(settled(app))
}

// Why: a finished drive_create as the store replays it into the open
// session: the tool part with its receipt, which opens the document.
pub(super) fn create_replayed(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = opened(o)?;
    if !drive::admitted(&app) {
        return Err(SceneError::NotAdmitted(drive::ID));
    }
    let session = o.session.id.clone();
    let model = o.models.first().map_or(FALLBACK_MODEL, |m| m.id.as_str());
    let clock = IdClock::new();
    let user = UserMessage::new(&clock, session.clone(), "build", model);
    let reply = AssistantMessage::new(&clock, session.clone(), user.id.clone(), "build", model);
    let state = ToolState::Completed {
        input: json!({ "name": "Launch plan.md" }),
        output: "Created Launch plan.md".to_owned(),
        title: "Created Launch plan.md".to_owned(),
        metadata: decode(json!({
            "outcome": "created",
            "document_id": DOCUMENT,
            "revision_id": REVISION
        }))?,
        attachments: Vec::new(),
        started: 0,
        ended: 0,
    };
    let body = PartBody::Tool {
        call_id: PartCallId::try_new("call_tour_create".to_owned())?,
        tool: "drive_create".to_owned(),
        state: Box::new(state),
    };
    let part = Part::new(&clock, session.clone(), reply.id.clone(), body);
    app.on(Event::Changes(vec![
        Change::MessageUpdated(user.into()),
        Change::MessageUpdated(reply.into()),
        Change::PartUpdated(part),
    ]));
    app.on(Event::Engine(vec![EngineEvent::Status {
        session,
        status: RunStatus::Idle,
    }]));
    let opened = matches!(
        app.work.pane.current(),
        Some(WorkSubject::Document { id, .. }) if id == DOCUMENT
    );
    if !opened {
        return Err(SceneError::Unmet(
            "the replayed receipt did not open the document",
        ));
    }
    Ok(settled(app))
}
