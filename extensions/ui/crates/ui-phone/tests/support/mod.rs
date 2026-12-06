// Shared by the phone's headless tests: a phone at a fixed clock with a
// device in memory, a runtime that polls like the host's, element lookups,
// taps, and the checks every state takes (labels, touch targets).
#![allow(
    dead_code,
    unused_imports,
    reason = "each test module uses its own part"
)]

use std::sync::Arc;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use systemprompt_identifiers::{CallId, ContextId};
use systemprompt_ui_phone::components::locale::Elapsed;
use systemprompt_ui_phone::components::theme::rune::{Env, Runtime};
use systemprompt_ui_phone::entry::install_theme;
use systemprompt_ui_phone::model::{Admitted, ListPhase, RunRow, Tone};
use systemprompt_ui_phone::{MemoryPlatform, PhoneState, Screen, view};
use systemprompt_ui_sections::approvals::model::WaitingApproval;
use systemprompt_ui_sections::approvals::{Queue, QueueStanding};
use systemprompt_ui_sections::conversation::model::{
    AgentChoice, Day, Line, SessionKind, SessionRow, SessionStanding, ToolCall, ToolStanding,
};
use systemprompt_ui_sections::conversation::transcript::{Transcript, TranscriptLoad};
use systemprompt_ui_sections::notifications::model::{Notice, NoticeDay, Subject};
use systemprompt_ui_sections::notifications::{Feed, FeedStanding};
use systemprompt_ui_sections::row::RowRef;
pub(crate) use systemprompt_ui_tour::probe::{TOUCH, assert_labelled, assert_touch, find, has};

pub(crate) const COMPACT: (f32, f32) = (390.0, 844.0);
pub(crate) const REGULAR: (f32, f32) = (1024.0, 768.0);
const HZ: f64 = 120.0;
const SETTLE: f64 = 2.0;

pub(crate) fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 30, 9, 0, 0)
        .single()
        .expect("a valid instant")
}

pub(crate) fn minutes_ago(minutes: i64) -> DateTime<Utc> {
    now() - TimeDelta::minutes(minutes)
}

pub(crate) fn phone(size: (f32, f32)) -> (PhoneState, Arc<MemoryPlatform>) {
    install_theme();
    let platform = Arc::new(MemoryPlatform::default());
    let state = PhoneState::offline(size, Arc::<MemoryPlatform>::clone(&platform)).at(now());
    (state, platform)
}

pub(crate) fn signed_in(size: (f32, f32)) -> (PhoneState, Arc<MemoryPlatform>) {
    let (mut state, platform) = phone(size);
    state.admitted = Admitted::ALL;
    state.routes.reset(Screen::Home);
    state.user = Some("Ada".to_owned());
    state.instance = Some("Acme".to_owned());
    "Hello, Ada".clone_into(&mut state.home.greeting);
    (state, platform)
}

pub(crate) fn run(state: PhoneState, size: (f32, f32), dark: bool) -> Runtime<PhoneState> {
    let mut rt = Runtime::new(state, view::view, size, Env::new(dark, 2.0));
    rt.poll = Some(|state, _, tx| state.poll(tx));
    rt.frame(0.0);
    rt
}

pub(crate) fn settle(rt: &mut Runtime<PhoneState>) {
    for _ in 0..(SETTLE * HZ) as usize {
        rt.frame(1.0 / HZ);
    }
}

// Every text and label in the tree, joined, for word checks.
pub(crate) fn words(rt: &Runtime<PhoneState>) -> String {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .flat_map(|e| [e.text, e.label])
        .flatten()
        .collect::<Vec<_>>()
        .join(" | ")
}

pub(crate) fn tap(rt: &mut Runtime<PhoneState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no element keyed {key} to tap"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

const LAPSE_MINUTES: i64 = 30;

// A call held `minutes` ago that lapses half an hour after it was asked.
pub(crate) fn approval(id: &str, minutes: i64) -> WaitingApproval {
    WaitingApproval {
        call: RowRef(id.to_owned()),
        tool: "edit".to_owned(),
        agent: "builder".to_owned(),
        summary: "Edit src/lib.rs".to_owned(),
        widening: None,
        rule: None,
        asked: Elapsed::Minutes(minutes.unsigned_abs()),
        lapses_in_ms: TimeDelta::minutes(LAPSE_MINUTES - minutes).num_milliseconds(),
        lasting_offered: true,
    }
}

pub(crate) fn notice(id: &str, title: &str, body: &str, minutes: u64, unread: bool) -> Notice {
    Notice {
        id: RowRef(id.to_owned()),
        title: title.to_owned(),
        body: body.to_owned(),
        day: NoticeDay::Today,
        ago: Elapsed::from_seconds(minutes * 60),
        unread,
        subject: Subject::Feed,
        from: systemprompt_ui_sections::notifications::Provenance::default(),
    }
}

// The inbox as the section holds it once the feed has answered.
pub(crate) fn with_inbox(state: &mut PhoneState, notices: Vec<Notice>) {
    let unread = notices.iter().filter(|n| n.unread).count();
    state.notifications.feed = Some(Feed {
        notices,
        unread: u64::try_from(unread).expect("a count"),
        capped: false,
        more: false,
        standing: FeedStanding::Live,
    });
}

pub(crate) fn context(n: u8) -> ContextId {
    ContextId::try_new(format!("00000000-0000-4000-8000-{n:012}")).expect("a context id")
}

pub(crate) fn run_row(n: u8, minutes: i64) -> RunRow {
    RunRow {
        id: context(n),
        title: format!("Fix the build {n}"),
        agent: "builder".to_owned(),
        state: "Running".to_owned(),
        tone: Tone::Active,
        mode: "Remote".to_owned(),
        pending: 0,
        created_at: minutes_ago(minutes + 10),
        updated_at: minutes_ago(minutes),
    }
}

// The queue as the section holds it once the instance has answered.
pub(crate) fn with_approvals(state: &mut PhoneState, rows: Vec<WaitingApproval>) {
    state.approvals.queue = Some(Queue {
        waiting: rows,
        recent: Vec::new(),
        standing: QueueStanding::Live,
    });
}

pub(crate) fn with_agents(state: &mut PhoneState, names: &[&str]) {
    let agents = names.iter().map(|name| AgentChoice {
        name: (*name).to_owned(),
        description: format!("What {name} is for."),
    });
    state.set_agents(agents.collect());
}

pub(crate) fn row_of(n: u8) -> RowRef {
    RowRef(context(n).to_string())
}

// A session last touched `minutes` ago; the fixtures' now is 09:00, so the
// day follows from the minutes.
pub(crate) fn session_row(n: u8, title: &str, agent: &str, minutes: i64) -> SessionRow {
    let day = match minutes {
        m if m <= 9 * 60 => Day::Today,
        m if m <= 33 * 60 => Day::Yesterday,
        _ => Day::Earlier,
    };
    SessionRow {
        id: row_of(n),
        title: title.to_owned(),
        agent: agent.to_owned(),
        kind: SessionKind::Chat,
        standing: SessionStanding::Done,
        day,
        updated: Elapsed::from_seconds(minutes.unsigned_abs() * 60),
    }
}

pub(crate) fn with_sessions(state: &mut PhoneState, rows: Vec<SessionRow>) {
    state.conversation.sessions.rows = Some(rows);
}

pub(crate) fn mine(text: &str, minutes: i64) -> Line {
    Line::Mine {
        text: text.to_owned(),
        at: Some(systemprompt_ui_phone::clock::absolute(minutes_ago(minutes))),
    }
}

pub(crate) fn reply(text: &str, complete: bool) -> Line {
    Line::Reply {
        text: text.to_owned(),
        complete,
    }
}

pub(crate) fn tools(names: &[&str]) -> Line {
    let calls = names.iter().map(|name| ToolCall {
        name: (*name).to_owned(),
        detail: String::new(),
        standing: ToolStanding::Done,
    });
    Line::Tools(calls.collect())
}

// A conversation with builder, read and on screen.
pub(crate) fn open_chat(state: &mut PhoneState, lines: Vec<Line>) {
    state.conversation.open = Some(Transcript {
        agent: "builder".to_owned(),
        load: TranscriptLoad::Ready,
        lines,
        ..Transcript::default()
    });
}

pub(crate) fn open(state: &mut PhoneState) -> &mut Transcript {
    state
        .conversation
        .open
        .as_mut()
        .expect("an open conversation")
}
