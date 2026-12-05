//! The working pane's artifact keys in the drawn window: with focus in the
//! pane, Mod+Shift+C copies a table and Mod+Enter submits a form, each
//! reaching the host as the pane's press does; a key the shown artifact
//! cannot take passes on.

use systemprompt_engine::run::{EngineEvent, RunStatus};
use systemprompt_engine::store::Change;
use systemprompt_models::session::{
    Artifact, ArtifactBody, ArtifactId, Cell as StoredCell, FieldKind, FormField,
};
use systemprompt_ui_tour::capture;
use systemprompt_ui_tour::cell::BRAND_SCHEME;
use systemprompt_ui_views::artifact::{COPY_KEY, SUBMIT_KEY};
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};

use super::super::work::{WorkEffect, on_change};
use super::super::{Effect, Event, LiveApp, view};
use super::session;
use super::work_pane::open_session;

const WINDOW: (f32, f32) = (1200.0, 800.0);

fn artifact(body: ArtifactBody) -> Artifact {
    Artifact {
        id: ArtifactId::new("art-keys"),
        session_id: session(3),
        message_id: None,
        title: "Trip".to_owned(),
        version: 1,
        body,
        created: 0,
        updated: 0,
    }
}

fn drawn(body: ArtifactBody, focus: &'static str) -> Runtime<LiveApp> {
    let mut app = open_session();
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: session(3),
        status: RunStatus::Busy,
    }]));
    on_change(&mut app, &Change::ArtifactUpdated(artifact(body)));
    app.take_effects();
    let mut rt = capture::start(app, view::view, BRAND_SCHEME[0], WINDOW);
    rt.update(move |_, tx| tx.focus_when_shown(focus, true));
    for _ in 0..60 {
        rt.frame(1.0 / 60.0);
    }
    rt
}

fn chord(letter: Key, shift: bool) -> KeyEvent {
    let mut mods = Mods {
        cmd: true,
        shift,
        ..Mods::default()
    };
    if cfg!(target_os = "macos") {
        mods.logo = true;
    } else {
        mods.ctrl = true;
    }
    KeyEvent { key: letter, mods }
}

fn press(rt: &mut Runtime<LiveApp>, ev: KeyEvent) -> Vec<Effect> {
    rt.key(ev);
    rt.frame(1.0 / 60.0);
    let mut effects = Vec::new();
    rt.update(|app, _| effects = app.take_effects());
    effects
}

#[test]
fn mod_shift_c_copies_the_table_in_the_pane() {
    let table = ArtifactBody::Table {
        columns: Vec::new(),
        rows: vec![vec![StoredCell::Text("Lisbon".to_owned())]],
    };
    let mut rt = drawn(table, COPY_KEY);
    let effects = press(&mut rt, chord(Key::Text("C".to_owned()), true));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Copy(text) if text.contains("Lisbon"))),
        "the table goes to the clipboard: {effects:?}"
    );
}

#[test]
fn mod_enter_submits_the_form_and_passes_on_a_table() {
    let form = ArtifactBody::Form {
        fields: vec![FormField {
            key: "city".to_owned(),
            label: "City".to_owned(),
            kind: FieldKind::Text,
            required: false,
            placeholder: None,
        }],
        submit_label: None,
    };
    let mut rt = drawn(form, SUBMIT_KEY);
    let effects = press(&mut rt, chord(Key::Enter, false));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::SubmitForm { .. }))),
        "the form is submitted: {effects:?}"
    );
    let table = ArtifactBody::Table {
        columns: Vec::new(),
        rows: Vec::new(),
    };
    let mut rt = drawn(table, COPY_KEY);
    let effects = press(&mut rt, chord(Key::Enter, false));
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Work(WorkEffect::SubmitForm { .. }))),
        "a table has nothing to submit"
    );
}
