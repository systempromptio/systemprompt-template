//! The person's layout: the conversation's width and which parts of a
//! message show, chosen from the host's methods and from Settings >
//! Appearance, reach the frame, are written to the window file (and put
//! back when the write fails) and come back on a relaunch.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::frame::TimelineWidth;
use systemprompt_ui_views::settings::{Pref, SaveState};

use super::super::effect::Listed;
use super::super::layout::{SavedWidth, set_pref};
use super::super::{Effect, Event, LiveApp, Start};
use super::sessions::row;
use super::{account, failed, signed_in};

fn on_a_session() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20)],
        children: Vec::new(),
    })));
    app.on(Event::Started(Ok(row(3, 30))));
    app.take_effects();
    app
}

#[test]
fn a_width_is_written_and_comes_back_on_a_relaunch() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Wide));
    assert_eq!(app.layout().timeline, TimelineWidth::Wide);
    assert_eq!(app.settings.saves.get("timeline"), SaveState::Saving);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::SavePrefs(p)] if p.layout.timeline == SavedWidth::Wide
    ));
    app.on(Event::PrefsSaved(Ok(())));
    assert_eq!(app.settings.saves.get("timeline"), SaveState::Saved);
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: app.prefs(),
        ..Start::default()
    });
    assert_eq!(again.layout().timeline, TimelineWidth::Wide);
}

#[test]
fn the_same_choice_writes_nothing_and_a_failed_write_is_put_back() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Comfortable));
    assert_eq!(app.take_effects().len(), 0);
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Focused));
    app.take_effects();
    app.on(Event::PrefsSaved(Err(failed("the disk is full"))));
    assert_eq!(app.layout().timeline, TimelineWidth::Comfortable);
    assert!(matches!(
        app.settings.saves.get("timeline"),
        SaveState::Refused { cause } if cause.contains("full")
    ));
}

#[test]
fn a_settings_change_reaches_the_frame_and_the_reading() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::Timeline(TimelineWidth::Wide));
    set_pref(&mut app, Pref::WrapCode(false));
    assert_eq!(app.frame_layout().timeline, TimelineWidth::Wide);
    assert!(!app.frame_layout().wrap_code);
    assert_eq!(app.prefs().layout.timeline, SavedWidth::Wide);
    assert!(!app.prefs().layout.wrap_code);
}

#[test]
fn a_choice_this_window_does_not_apply_is_refused_not_saved() {
    let mut app = on_a_session();
    set_pref(&mut app, Pref::FontSize(2));
    assert_eq!(app.take_effects().len(), 0);
    assert!(matches!(
        app.settings.saves.get("font-size"),
        SaveState::Refused { .. }
    ));
}
