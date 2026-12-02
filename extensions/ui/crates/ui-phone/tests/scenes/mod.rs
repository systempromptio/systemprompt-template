// Fixtures for the look tests and the pictures: every screen with rich
// content, so a contrast walk or a picture sees each surface and tier.

#![allow(dead_code, reason = "each test module uses its own part")]

use chrono::TimeDelta;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::model::{
    ChatLine, CommentLine, DecidedRow, DocRow, EventLine, HeldCard, InboxRow, ListPhase,
    ScheduleNote, ScheduleRow, SessionRow, Suggestion, Tone,
};
use systemprompt_ui_phone::{Destination, PhoneState, Screen};
use systemprompt_ui_views::settings::SettingsSection;

use crate::support::{
    COMPACT, approval, minutes_ago, now, phone, run_row, signed_in, with_approvals,
};

const REPLY: &str = "The stream drops because `stream.ts` only reconnects on an **error** event.\n\n```ts\nconst QUIET_MS = 25_000\n```\n\nTreat silence as failure and reconnect with backoff.";

fn session(id: &str, title: &str, tone: Tone, minutes: i64) -> SessionRow {
    SessionRow {
        id: id.to_owned(),
        title: title.to_owned(),
        mode: "Chat".to_owned(),
        tone,
        run: false,
        updated_at: minutes_ago(minutes),
        agent: "builder".to_owned(),
    }
}

pub(crate) fn home() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.chat.agents = vec!["builder".to_owned(), "writer".to_owned()];
    state.home.suggestions = vec![
        Suggestion {
            destination: Destination::Approvals,
            label: "Approvals".to_owned(),
            count: 2,
        },
        Suggestion {
            destination: Destination::Inbox,
            label: "Inbox".to_owned(),
            count: 3,
        },
        Suggestion {
            destination: Destination::Runs,
            label: "Runs".to_owned(),
            count: 0,
        },
    ];
    with_approvals(&mut state, vec![approval("a1", 5), approval("a2", 9)]);
    state.inbox.unread = 3;
    state.runs.rows = vec![run_row("r1", 2)];
    state.sessions = vec![
        session(
            "c1",
            "Fix flaky reconnect in the event stream",
            Tone::Waiting,
            30,
        ),
        session(
            "c2",
            "Sidebar shows stale session titles",
            Tone::Good,
            60 * 20,
        ),
        session("c3", "Migrate config loader", Tone::Neutral, 60 * 50),
    ];
    state
}

pub(crate) fn drawer() -> PhoneState {
    let mut state = home();
    state.drawer.open();
    state
}

pub(crate) fn conversation() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Chat);
    state.chat.open = true;
    "builder".clone_into(&mut state.chat.agent);
    state.chat.phase = ListPhase::Content;
    state.chat.lines = vec![
        ChatLine::Me {
            text: "The event stream drops after the laptop sleeps. Can you find out why?"
                .to_owned(),
            at: Some(minutes_ago(3)),
        },
        ChatLine::Tool {
            name: "read".to_owned(),
            finished: true,
        },
        ChatLine::Tool {
            name: "grep".to_owned(),
            finished: true,
        },
        ChatLine::Agent {
            text: REPLY.to_owned(),
            complete: true,
        },
        ChatLine::Me {
            text: "Fix it".to_owned(),
            at: Some(minutes_ago(1)),
        },
        ChatLine::Agent {
            text: "Editing `stream.ts` now".to_owned(),
            complete: false,
        },
    ];
    state.chat.streaming = true;
    state.chat.held = vec![HeldCard {
        id: "c9".to_owned(),
        tool: "edit".to_owned(),
        summary: "Edit src/stream.ts".to_owned(),
        expires_at: now() + TimeDelta::minutes(20),
    }];
    state
}

// A finished reply and the mic listening for the next message.
pub(crate) fn listening() -> PhoneState {
    let mut state = conversation();
    state.chat.lines.truncate(4);
    state.chat.streaming = false;
    state.chat.held.clear();
    state.listening = true;
    state
}

pub(crate) fn agents() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Chat);
    state
}

pub(crate) fn approvals() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Approvals);
    state.approvals.decided = vec![DecidedRow {
        id: "a0".to_owned(),
        tool: "deploy".to_owned(),
        outcome: "Allowed".to_owned(),
        tone: Tone::Good,
        by: Some("ada".to_owned()),
        at: minutes_ago(40),
        elsewhere: false,
    }];
    state
}

pub(crate) fn request() -> PhoneState {
    let mut state = approvals();
    state.routes.push(Screen::Approval("a1".to_owned()));
    state
}

pub(crate) fn runs() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Runs);
    state.runs.phase = ListPhase::Content;
    let mut done = run_row("r2", 90);
    "Completed".clone_into(&mut done.state);
    done.tone = Tone::Good;
    state.runs.rows = vec![run_row("r1", 2), done];
    state.runs.has_more = true;
    state
}

pub(crate) fn run() -> PhoneState {
    let mut state = runs();
    state.routes.push(Screen::Run("r1".to_owned()));
    "r1".clone_into(&mut state.run.id);
    state.run.phase = ListPhase::Content;
    state.run.header = Some(run_row("r1", 2));
    state.run.events = vec![
        EventLine {
            seq: 1,
            kind: "Step".to_owned(),
            text: "Plan the change".to_owned(),
            at: minutes_ago(3),
        },
        EventLine {
            seq: 2,
            kind: "Message".to_owned(),
            text: "Done".to_owned(),
            at: minutes_ago(2),
        },
    ];
    state
}

pub(crate) fn start() -> PhoneState {
    let mut state = runs();
    state.open_start();
    state.start_draft.prompt = TextEdit::new("Upgrade the lockfile and run the tests");
    state
}

pub(crate) fn schedule_row(id: &str, name: &str, paused: Option<&str>) -> ScheduleRow {
    ScheduleRow {
        id: id.to_owned(),
        name: name.to_owned(),
        agent: "builder".to_owned(),
        cadence: "0 6 * * *".to_owned(),
        every: "Every day at 06:00 UTC".to_owned(),
        paused: paused.map(str::to_owned),
        next_at: Some(now() + TimeDelta::hours(21)),
        last_at: Some(minutes_ago(60 * 3)),
        changing: false,
    }
}

pub(crate) fn schedules() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Schedules);
    state.schedules.phase = ListPhase::Content;
    state.schedules.rows = vec![
        schedule_row("s1", "Nightly dependency check", None),
        schedule_row(
            "s2",
            "Weekly report",
            Some("Paused after repeated failures"),
        ),
    ];
    state.schedules.note = Some(ScheduleNote::Fired {
        name: "Nightly dependency check".to_owned(),
        run: "r1".to_owned(),
    });
    state
}

pub(crate) fn new_schedule() -> PhoneState {
    let mut state = schedules();
    state.schedules.note = None;
    state.open_schedule_form();
    state.schedule_draft.name = TextEdit::new("Weekday triage");
    state.schedule_draft.cron = TextEdit::new("0 9 * * 1-5");
    state
}

pub(crate) fn inbox() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Inbox);
    state.inbox.phase = ListPhase::Content;
    state.inbox.rows = vec![
        InboxRow {
            id: "n1".to_owned(),
            title: "Run finished".to_owned(),
            body: "Fix the build finished".to_owned(),
            at: minutes_ago(3),
            unread: true,
        },
        InboxRow {
            id: "n2".to_owned(),
            title: "Mentioned you".to_owned(),
            body: "ada: can you look at this".to_owned(),
            at: minutes_ago(80),
            unread: false,
        },
    ];
    state
}

pub(crate) fn documents() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Documents);
    state.documents.phase = ListPhase::Content;
    state.documents.rows = vec![
        DocRow {
            id: "f1".to_owned(),
            name: "Plans".to_owned(),
            folder: true,
            updated_at: None,
        },
        DocRow {
            id: "d1".to_owned(),
            name: "Roadmap".to_owned(),
            folder: false,
            updated_at: Some(minutes_ago(60)),
        },
    ];
    state
}

pub(crate) fn document() -> PhoneState {
    let mut state = documents();
    state.routes.push(Screen::Document("d1".to_owned()));
    "d1".clone_into(&mut state.document.id);
    "Roadmap".clone_into(&mut state.document.name);
    state.document.path = Some("Plans/Roadmap.md".to_owned());
    state.document.phase = ListPhase::Content;
    state.document.comments = vec![CommentLine {
        id: "c1".to_owned(),
        author: "ada".to_owned(),
        body: "Looks good".to_owned(),
        at: Some(minutes_ago(5)),
        resolved: false,
    }];
    state
}

pub(crate) fn preferences() -> PhoneState {
    let mut state = home();
    state.routes.reset(Screen::Preferences);
    state.preferences.phase = ListPhase::Content;
    "acme.example".clone_into(&mut state.preferences.instance);
    "0.87.0".clone_into(&mut state.preferences.version);
    state
}

fn setting(section: SettingsSection) -> PhoneState {
    let mut state = preferences();
    state.routes.push(Screen::Setting(section));
    state
}

pub(crate) fn appearance() -> PhoneState {
    setting(SettingsSection::Appearance)
}

pub(crate) fn account() -> PhoneState {
    setting(SettingsSection::Account)
}

pub(crate) fn sign_in() -> PhoneState {
    let (mut state, _) = phone(COMPACT);
    state.address = TextEdit::new("");
    state
}

// A scene builds its state afresh each time it is drawn.
pub(crate) type Scene = fn() -> PhoneState;

// Every scene by name.
pub(crate) const ALL: &[(&str, Scene)] = &[
    ("home", home),
    ("drawer", drawer),
    ("chat", conversation),
    ("listening", listening),
    ("agents", agents),
    ("approvals", approvals),
    ("approval", request),
    ("runs", runs),
    ("run", run),
    ("start", start),
    ("schedules", schedules),
    ("new-schedule", new_schedule),
    ("inbox", inbox),
    ("documents", documents),
    ("document", document),
    ("preferences", preferences),
    ("appearance", appearance),
    ("account", account),
    ("signin", sign_in),
];
