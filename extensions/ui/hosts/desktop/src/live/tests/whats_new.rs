//! What's New: shown on the first launch of a new version when release
//! notes were kept and the setting is on, once per version (the version
//! seen is saved with the window), never with the setting off or with no
//! notes kept, and "Don't show these again" turns the setting off.

use systemprompt_ui_views::frame::WhatsNew;

use super::super::update::{Marker, SavedUpdate, UpdateEvent};
use super::super::{Effect, Event, LiveApp};
use super::update_machine::{RUNNING, app_with, policy};

const NOTES: &str = "## New\n- the update pill";

fn installed(notes: Option<&str>) -> Event {
    Event::Update(UpdateEvent::Marker(Some(Marker {
        version: RUNNING.to_owned(),
        ok: true,
        cause: None,
        notes: notes.map(str::to_owned),
    })))
}

fn launch(saved: SavedUpdate) -> LiveApp {
    let mut app = app_with(saved, policy());
    app.take_effects();
    app
}

fn saved_seen(app: &mut LiveApp) -> Option<SavedUpdate> {
    app.take_effects().into_iter().find_map(|e| match e {
        Effect::SavePrefs(prefs) => Some(prefs.update),
        _ => None,
    })
}

#[test]
fn the_first_launch_of_a_new_version_shows_its_notes_once() {
    let mut app = launch(SavedUpdate::default());
    app.on(installed(Some(NOTES)));
    assert_eq!(
        app.update.whats_new,
        Some(WhatsNew {
            version: RUNNING.to_owned(),
            notes: NOTES.to_owned(),
        })
    );
    let saved = saved_seen(&mut app).unwrap_or_else(|| panic!("the version seen is saved"));
    assert_eq!(saved.last_seen.as_deref(), Some(RUNNING));
    app.whats_new_done();
    assert!(app.update.whats_new.is_none());

    let mut again = launch(saved);
    again.on(installed(Some(NOTES)));
    assert!(again.update.whats_new.is_none(), "once per version");
    assert!(saved_seen(&mut again).is_none());
}

#[test]
fn the_switch_off_or_no_notes_kept_shows_nothing() {
    let off = SavedUpdate {
        release_notes: false,
        ..SavedUpdate::default()
    };
    let mut app = launch(off);
    app.on(installed(Some(NOTES)));
    assert!(app.update.whats_new.is_none());
    let mut app = launch(SavedUpdate::default());
    app.on(installed(None));
    assert!(app.update.whats_new.is_none());
    let mut app = launch(SavedUpdate::default());
    app.on(Event::Update(UpdateEvent::Marker(None)));
    assert!(app.update.whats_new.is_none());
    assert_eq!(
        saved_seen(&mut app).and_then(|s| s.last_seen).as_deref(),
        Some(RUNNING),
        "a launch with no marker still records the version seen"
    );
}

#[test]
fn dont_show_these_again_turns_the_setting_off() {
    let mut app = launch(SavedUpdate::default());
    app.on(installed(Some(NOTES)));
    app.take_effects();
    app.whats_new_mute();
    assert!(app.update.whats_new.is_none());
    let saved = saved_seen(&mut app).unwrap_or_else(|| panic!("saved"));
    assert!(!saved.release_notes);
}
