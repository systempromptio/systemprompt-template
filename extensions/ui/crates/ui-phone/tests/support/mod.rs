// Shared by the phone's headless tests: a phone at a fixed clock with a
// device in memory, a runtime that polls like the host's, element lookups,
// taps, and the checks every state takes (labels, touch targets).
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a test helper fails by panicking"
)]
#![allow(
    dead_code,
    unused_imports,
    reason = "each test module uses its own part"
)]

use std::sync::Arc;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use systemprompt_ui_phone::components::theme::rune::{Env, Runtime};
use systemprompt_ui_phone::entry::install_theme;
use systemprompt_ui_phone::model::{Admitted, ApprovalRow, ListPhase, RunRow, Tone};
use systemprompt_ui_phone::{MemoryPlatform, PhoneState, Screen, view};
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

#[expect(
    trivial_casts,
    reason = "the cast names the fn pointer type Rune stores"
)]
pub(crate) fn phone(size: (f32, f32)) -> (PhoneState, Arc<MemoryPlatform>) {
    install_theme();
    let platform = Arc::new(MemoryPlatform::default());
    let state = PhoneState::offline(size, Arc::clone(&platform) as _).at(now());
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

pub(crate) fn approval(id: &str, minutes: i64) -> ApprovalRow {
    ApprovalRow {
        id: id.to_owned(),
        tool: "edit".to_owned(),
        agent: "builder".to_owned(),
        summary: "Edit src/lib.rs".to_owned(),
        widening: None,
        rule: None,
        requested_at: minutes_ago(minutes),
        expires_at: minutes_ago(minutes) + TimeDelta::minutes(30),
        deciding: false,
    }
}

pub(crate) fn run_row(id: &str, minutes: i64) -> RunRow {
    RunRow {
        id: id.to_owned(),
        title: format!("Fix the build {id}"),
        agent: "builder".to_owned(),
        state: "Running".to_owned(),
        tone: Tone::Active,
        mode: "Remote".to_owned(),
        pending: 0,
        created_at: minutes_ago(minutes + 10),
        updated_at: minutes_ago(minutes),
    }
}

pub(crate) fn with_approvals(state: &mut PhoneState, rows: Vec<ApprovalRow>) {
    state.approvals.phase = if rows.is_empty() {
        ListPhase::Empty
    } else {
        ListPhase::Content
    };
    state.approvals.pending = rows;
}
