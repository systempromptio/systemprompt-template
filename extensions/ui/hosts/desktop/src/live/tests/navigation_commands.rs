//! The command spine's host arms: the previous and next session in the
//! list's order and those with activity, the session search and its
//! choice, full screen, About, the log folder, Quit, and the chords that
//! reach them.

use systemprompt_engine::run::RunStatus;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::frame::{FrameIntent, FrameOffers, frame_key};
use systemprompt_ui_views::pickers::{PickerIntent, PickerKind, PickerList};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::app_commands::{LOGS_NOT_SHOWN, SEARCH_OPENER, step};
use super::super::drive::keys_of;
use super::super::effect::Listed;
use super::super::{Effect, Event, LiveApp, intents};
use super::sessions::row;
use super::{failed, session, signed_in};

// Why: the list orders by the last update, newest first: 3, 2, 1.
fn listed() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20), row(3, 30)],
        children: Vec::new(),
    })));
    app.take_effects();
    app
}

fn record(seen: &mut Vec<FrameIntent>, intent: FrameIntent) {
    seen.push(intent);
}

fn chorded(spec: &str) -> Vec<FrameIntent> {
    let mut seen = Vec::new();
    for ev in keys_of(&format!(r#"{{"chord": "{spec}"}}"#)) {
        frame_key(&mut seen, &ev, FrameOffers::ALL, record);
    }
    seen
}

#[test]
fn step_wraps_and_skips_rows_without_activity_when_asked() {
    let rows = [(1, false), (2, true), (3, false)];
    assert_eq!(step(&rows, None, true, false), Some(1));
    assert_eq!(step(&rows, None, false, false), Some(3));
    assert_eq!(step(&rows, Some(&3), true, false), Some(1));
    assert_eq!(step(&rows, Some(&1), false, false), Some(3));
    assert_eq!(step(&rows, Some(&3), true, true), Some(2));
    assert_eq!(
        step(&rows, Some(&2), true, true),
        None,
        "only itself has activity"
    );
    assert_eq!(step::<u8>(&[], None, true, false), None);
}

#[test]
fn next_and_previous_session_follow_the_list_and_wrap() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::NextSession);
    assert_eq!(app.current(), Some(&session(3)));
    intents::frame(&mut app, FrameIntent::NextSession);
    assert_eq!(app.current(), Some(&session(2)));
    intents::frame(&mut app, FrameIntent::PrevSession);
    intents::frame(&mut app, FrameIntent::PrevSession);
    assert_eq!(
        app.current(),
        Some(&session(1)),
        "back past the first wraps to the last"
    );
}

#[test]
fn the_unseen_steps_go_only_to_sessions_with_activity() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::NextUnseen);
    assert!(app.open.is_none(), "no session has activity yet");
    app.statuses.insert(session(1), RunStatus::Busy);
    intents::frame(&mut app, FrameIntent::SelectSession(session(3)));
    intents::frame(&mut app, FrameIntent::NextUnseen);
    assert_eq!(app.current(), Some(&session(1)));
    intents::frame(&mut app, FrameIntent::PrevUnseen);
    assert_eq!(
        app.current(),
        Some(&session(1)),
        "the only one with activity is open"
    );
}

#[test]
fn search_sessions_opens_the_session_picker_and_a_choice_opens_it() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::SearchSessions);
    assert_eq!(app.picker.kind(), Some(PickerKind::Session));
    assert_eq!(app.picker.opener(), Some(SEARCH_OPENER));
    let PickerList::Ready(items) = app.session_list() else {
        panic!("the listed sessions are ready");
    };
    assert_eq!(items.len(), 3);
    assert_eq!(app.picker_list(), PickerList::Ready(items));
    // Why: discard-ok: the opener takes focus back; this test reads no focus.
    let _opener = app.picker.close();
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef(session(2).as_str().to_owned())),
    );
    assert_eq!(app.current(), Some(&session(2)));
    assert_eq!(app.model, None, "a session's id is never taken for a model");
}

#[test]
fn the_app_commands_ask_the_window_for_their_effects() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::ToggleFullscreen);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::ToggleFullScreen]
    ));
    intents::frame(&mut app, FrameIntent::ExportLogs);
    assert!(matches!(&app.take_effects()[..], [Effect::RevealLogs]));
    intents::frame(&mut app, FrameIntent::Quit);
    assert!(matches!(&app.take_effects()[..], [Effect::Quit]));
}

#[test]
fn a_log_folder_that_did_not_open_says_so() {
    let mut app = listed();
    app.on(Event::LogsRevealed(Err(failed("no file manager"))));
    let shown = app.toasts.queue.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].spec.title, LOGS_NOT_SHOWN.text(Locale::En));
}

#[test]
fn about_opens_settings_at_its_section() {
    let mut app = listed();
    intents::frame(&mut app, FrameIntent::About);
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::About));
}

#[test]
fn the_spine_chords_reach_their_intents() {
    for (spec, intent) in [
        ("Mod+[", FrameIntent::GoBack),
        ("Mod+]", FrameIntent::GoForward),
        ("Alt+Up", FrameIntent::PrevSession),
        ("Alt+Down", FrameIntent::NextSession),
        ("Alt+Shift+Up", FrameIntent::PrevUnseen),
        ("Alt+Shift+Down", FrameIntent::NextUnseen),
        ("Mod+Shift+F", FrameIntent::SearchSessions),
        ("Mod+Shift+T", FrameIntent::ReopenClosedSession),
    ] {
        assert_eq!(chorded(spec), vec![intent], "{spec}");
    }
}
