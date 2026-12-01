// Shared by the phone's headless tests: a phone at a fixed clock with a
// device in memory, a runtime that polls like the host's, element lookups,
// taps, and the checks every state takes (labels, touch targets).

#![allow(dead_code, reason = "each test module uses its own part")]

use std::sync::Arc;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use systemprompt_ui_phone::components::theme::rune::{ElementInfo, Env, Runtime};
use systemprompt_ui_phone::entry::install_theme;
use systemprompt_ui_phone::model::{Admitted, ApprovalRow, ListPhase, RunRow, Tone};
use systemprompt_ui_phone::{MemoryPlatform, PhoneState, Screen, view};

pub const COMPACT: (f32, f32) = (390.0, 844.0);
pub const REGULAR: (f32, f32) = (1024.0, 768.0);
pub const TOUCH: f32 = 44.0;
const HZ: f64 = 120.0;
const SETTLE: f64 = 2.0;

pub fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 30, 9, 0, 0)
        .single()
        .expect("a valid instant")
}

pub fn minutes_ago(minutes: i64) -> DateTime<Utc> {
    now() - TimeDelta::minutes(minutes)
}

pub fn phone(size: (f32, f32)) -> (PhoneState, Arc<MemoryPlatform>) {
    install_theme();
    let platform = Arc::new(MemoryPlatform::default());
    let state = PhoneState::offline(size, Arc::clone(&platform) as _).at(now());
    (state, platform)
}

pub fn signed_in(size: (f32, f32)) -> (PhoneState, Arc<MemoryPlatform>) {
    let (mut state, platform) = phone(size);
    state.admitted = Admitted::ALL;
    state.routes.reset(Screen::Home);
    state.user = Some("Ada".to_owned());
    state.instance = Some("Acme".to_owned());
    state.home.greeting = "Hello, Ada".to_owned();
    (state, platform)
}

pub fn run(state: PhoneState, size: (f32, f32), dark: bool) -> Runtime<PhoneState> {
    let mut rt = Runtime::new(state, view::view, size, Env::new(dark, 2.0));
    rt.poll = Some(|state, _, tx| state.poll(tx));
    rt.frame(0.0);
    rt
}

pub fn settle(rt: &mut Runtime<PhoneState>) {
    for _ in 0..(SETTLE * HZ) as usize {
        rt.frame(1.0 / HZ);
    }
}

pub fn find(rt: &Runtime<PhoneState>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

pub fn has(rt: &Runtime<PhoneState>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

// Every text and label in the tree, joined, for word checks.
pub fn words(rt: &Runtime<PhoneState>) -> String {
    rt.elements()
        .into_iter()
        .filter(|e| !e.exiting)
        .flat_map(|e| [e.text, e.label])
        .flatten()
        .collect::<Vec<_>>()
        .join(" | ")
}

pub fn tap(rt: &mut Runtime<PhoneState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("no element keyed {key} to tap"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
}

// Every focusable element has a role and a label.
pub fn assert_labelled(rt: &Runtime<PhoneState>) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
    {
        assert!(!e.role.is_empty(), "{:?} has no role", e.key);
        assert!(
            e.label.as_deref().is_some_and(|l| !l.is_empty()),
            "{:?} ({}) has no label",
            e.key,
            e.role
        );
    }
}

// At Compact every focusable control is at least 44 pt tall.
pub fn assert_touch(rt: &Runtime<PhoneState>) {
    for e in rt
        .elements()
        .into_iter()
        .filter(|e| e.focusable && !e.exiting)
    {
        if e.role == "textbox" || e.role == "heading" || e.rect[3] == 0.0 {
            continue;
        }
        assert!(
            e.rect[3] + 0.5 >= TOUCH,
            "{:?} ({}) is {} tall",
            e.key,
            e.role,
            e.rect[3]
        );
    }
}

pub fn approval(id: &str, minutes: i64) -> ApprovalRow {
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

pub fn run_row(id: &str, minutes: i64) -> RunRow {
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

pub fn with_approvals(state: &mut PhoneState, rows: Vec<ApprovalRow>) {
    state.approvals.phase = if rows.is_empty() {
        ListPhase::Empty
    } else {
        ListPhase::Content
    };
    state.approvals.pending = rows;
}
