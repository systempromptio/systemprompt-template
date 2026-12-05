//! Home empty and with the project's sessions; Governance with a dozen
//! decisions, with one open and with none; the inbox unread, read and
//! empty; and Brain, Governance and the inbox each in the working pane
//! beside the conversation.

use chrono::Utc;
use systemprompt_engine::run::{CallId, RunStatus};
use systemprompt_harness::client::screen::governance::{
    DecisionRecord, InstanceName, Ruling, SyncLine,
};
use systemprompt_ui_desktop::live::destinations::governance::{
    self, GovernanceEvent, GovernanceRead,
};
use systemprompt_ui_desktop::live::destinations::notifications::{self, NoticeEvent};
use systemprompt_ui_desktop::live::effect::{Listed, Loaded};
use systemprompt_ui_desktop::live::{Event, LiveApp, intents, work};
use systemprompt_ui_screens::build::destinations::DestinationAdmission;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::{self as views, GovernanceIntent, LiveLine};

use super::super::states_inbox::{inbox_of, notice};
use super::super::{Observed, SceneError, settled, signed_in, states_section};

const TOOLS: [(&str, &str); 12] = [
    ("read", "README.md"),
    ("shell", "echo AKIA..."),
    ("edit", "src/billing/queue.rs"),
    ("web_fetch", "https://status.example/api/v2/summary.json"),
    ("read", "docs/release-notes/2026-12.md"),
    ("shell", "git push --force origin main"),
    ("glob", "**/*.rs"),
    ("drive_create", "Launch plan.md"),
    ("shell", "rm -rf build/"),
    ("read", ".env"),
    ("grep", "TODO"),
    (
        "edit",
        "services/web/templates/partials/a-very-long-file-name-for-the-footer.html",
    ),
];

const NOTICES: [&str; 12] = [
    "Priya mentioned you in Launch plan",
    "Your routine Morning digest finished",
    "Approval needed: git push",
    "Sam shared Quarterly governance review for the platform team with you",
    "Build failed",
    "Brain proposal waiting",
    "Comment on Pricing page copy",
    "Ada replied",
    "Export to the data warehouse stopped at 02:00 and has not resumed since",
    "New sign-in on Windows",
    "Retro notes ready",
    "Q3",
];

fn home_of(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    intents::frame(&mut app, FrameIntent::OpenHome);
    Ok(settled(app))
}

pub(super) fn home_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    let empty = Observed {
        listed: Listed::default(),
        ..o.clone()
    };
    home_of(&empty)
}

pub(super) fn home_sessions(o: &Observed) -> Result<LiveApp, SceneError> {
    home_of(o)
}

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

fn decisions(o: &Observed) -> Result<Vec<DecisionRecord>, SceneError> {
    TOOLS
        .iter()
        .enumerate()
        .map(|(n, (tool, subject))| {
            let ruling = if n % 4 == 1 {
                Ruling::Deny {
                    reason: "secret_scan: an AWS access key".to_owned(),
                }
            } else {
                Ruling::Allow
            };
            Ok(DecisionRecord {
                session: o.session.id.clone(),
                call: CallId::try_new(format!("call_page_{n}"))?,
                tool: (*tool).to_owned(),
                subject: (*subject).to_owned(),
                ruling,
                at: Utc::now(),
            })
        })
        .collect()
}

fn judged(o: &Observed, decisions: Vec<DecisionRecord>) -> Result<LiveApp, SceneError> {
    let mut app = opened(o)?;
    work::open_destination(&mut app, DestinationView::Governance);
    if !governance::is_open(&app) {
        return Err(SceneError::NotAdmitted(governance::ID));
    }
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

pub(super) fn governance_list(o: &Observed) -> Result<LiveApp, SceneError> {
    judged(o, decisions(o)?).map(settled)
}

pub(super) fn governance_open(o: &Observed) -> Result<LiveApp, SceneError> {
    let mut app = judged(o, decisions(o)?)?;
    let line = LiveLine {
        locale: app.locale,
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
        .get(1)
        .map(|d| d.id.clone())
        .ok_or(SceneError::Unmet("no decision was read"))?;
    governance::intent(&mut app, GovernanceIntent::OpenDecision(id));
    Ok(settled(app))
}

pub(super) fn governance_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    judged(o, Vec::new()).map(settled)
}

pub(super) fn governance_pane(o: &Observed) -> Result<LiveApp, SceneError> {
    states_section::governance_chat(o)
}

fn inbox_with(o: &Observed, read: Option<bool>) -> Result<LiveApp, SceneError> {
    let mut notices = Vec::new();
    if let Some(read) = read {
        for (n, title) in NOTICES.iter().enumerate() {
            // Why: discard-ok: a fixture index is far below u32::MAX.
            let mut one = notice(u32::try_from(n + 1).unwrap_or_default(), read || n > 4)?;
            (*title).clone_into(&mut one.title);
            notices.push(one);
        }
    }
    let mut app = signed_in(o)?;
    work::open_destination(&mut app, DestinationView::Inbox);
    if !notifications::is_open(&app) {
        return Err(SceneError::NotAdmitted(notifications::ID));
    }
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(notices))));
    Ok(settled(app))
}

pub(super) fn inbox_unread(o: &Observed) -> Result<LiveApp, SceneError> {
    inbox_with(o, Some(false))
}

pub(super) fn inbox_read(o: &Observed) -> Result<LiveApp, SceneError> {
    inbox_with(o, Some(true))
}

pub(super) fn inbox_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    inbox_with(o, None)
}

pub(super) fn inbox_pane(o: &Observed) -> Result<LiveApp, SceneError> {
    states_section::inbox_chat(o)
}

pub(super) fn brain_pane(o: &Observed) -> Result<LiveApp, SceneError> {
    states_section::brain_chat(o)
}
