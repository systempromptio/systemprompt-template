//! The deny-with-reason stage drawn in the real window: the field stands
//! inside the window and holds focus, Enter there sends the denial with the
//! typed reason, and Escape backs out without denying.

use systemprompt_engine::run::{CallId, PermissionAsk, PermissionId, Reply, RunStatus};
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime, TextEdit};
use systemprompt_ui_views::docks::DockIntent;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::{ApprovalPhase, RowRef};

use super::super::effect::Loaded;
use super::super::{Effect, Event, LiveApp, intents, view};
use super::{session, signed_in};

const WINDOW: (f32, f32) = (1000.0, 800.0);
const FIELD: &str = "dock-reason-call_1";
const INPUT: &str = "dock-reason-call_1-input";

fn giving_reason() -> Runtime<LiveApp> {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(8)));
    app.take_effects();
    let ask = PermissionAsk {
        id: PermissionId::parse(&format!("per_{:026x}", 1)).unwrap_or_else(|e| panic!("{e}")),
        session: session(8),
        call_id: CallId::try_new("call_1".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "read".to_owned(),
        permission: "read".to_owned(),
        patterns: vec!["local.env".to_owned()],
        always: Vec::new(),
        title: "Read local.env".to_owned(),
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
        target: None,
    };
    app.on(Event::Loaded {
        id: session(8),
        result: Ok(Loaded {
            session: None,
            messages: Vec::new(),
            permissions: vec![ask],
            questions: Vec::new(),
            status: RunStatus::Busy,
        }),
    });
    intents::dock(
        &mut app,
        DockIntent::OpenReason(RowRef("call_1".to_owned())),
    );
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::FocusReason(key) if key == INPUT)),
        "opening the stage asks for the field's focus: {effects:?}"
    );
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    // Why: what the runner does with Effect::FocusReason.
    rt.update(|_, tx| tx.focus_when_shown(INPUT, true));
    settle(&mut rt);
    rt
}

fn settle(rt: &mut Runtime<LiveApp>) {
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
}

fn key(rt: &mut Runtime<LiveApp>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

fn field_rect(rt: &Runtime<LiveApp>) -> [f32; 4] {
    rt.elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(FIELD))
        .map_or_else(|| panic!("no {FIELD} drawn"), |e| e.visible)
}

fn focused_on_field(rt: &Runtime<LiveApp>) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| e.focused && !e.exiting && e.path.contains(FIELD))
}

#[test]
fn the_reason_field_is_in_the_window_and_holds_focus() {
    let rt = giving_reason();
    let r = field_rect(&rt);
    assert!(r[2] > 0.0 && r[3] > 0.0, "the field is visible: {r:?}");
    assert!(
        r[1] >= 0.0 && r[1] + r[3] <= WINDOW.1 + 0.5,
        "the field is inside the window: {r:?}"
    );
    assert!(focused_on_field(&rt), "the field holds focus as it opens");
}

#[test]
fn enter_in_the_field_sends_the_denial_with_the_reason() {
    let mut rt = giving_reason();
    rt.update(|app, _| {
        let edit = app.dock.text_mut("call_1");
        let focused = edit.focused;
        *edit = TextEdit::new("Read .env.example instead");
        edit.focused = focused;
    });
    rt.frame(1.0 / 60.0);
    key(&mut rt, Key::Enter);
    rt.update(|app, _| {
        let effects = app.take_effects();
        assert!(
            effects.iter().any(|e| matches!(
                e,
                Effect::Reply { call, reply: Reply::Reject { feedback: Some(why) }, .. }
                    if call == "call_1" && why == "Read .env.example instead"
            )),
            "{effects:?}"
        );
    });
}

#[test]
fn escape_in_the_field_backs_out_without_denying() {
    let mut rt = giving_reason();
    key(&mut rt, Key::Escape);
    rt.update(|app, _| {
        let effects = app.take_effects();
        assert!(
            !effects.iter().any(|e| matches!(e, Effect::Reply { .. })),
            "{effects:?}"
        );
        let phase = app.dock.requests().first().and_then(|r| match r {
            systemprompt_ui_views::docks::DockRequest::Approval(a) => Some(a.phase.clone()),
            _ => None,
        });
        assert_eq!(phase, Some(ApprovalPhase::Asking));
    });
}
