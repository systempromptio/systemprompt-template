//! The menu bar on the live window: a chosen item runs its intent through
//! the frame's handler and closes the bar, an item that cannot act now does
//! nothing, and the bar's keys step between menus and close them.

use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent};
use systemprompt_ui_views::frame::FrameIntent;

use super::super::{Effect, Page, intents, menubar};
use super::{session, signed_in};

#[test]
fn a_chosen_item_runs_its_intent_and_closes_the_bar() {
    let mut app = signed_in();
    let before = app.sidebar_open();
    app.menubar = Some("view".to_owned());
    menubar::choose(&mut app, "menu-ToggleSidebar");
    assert_eq!(app.sidebar_open(), !before);
    assert!(app.menubar.is_none());
    app.take_effects();
    menubar::choose(&mut app, "menu-NewSession");
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::FocusInput))
    );
    menubar::choose(&mut app, "menu-OpenHome");
    assert_eq!(app.page, Page::Home);
    menubar::choose(&mut app, "menu-OpenDestination-settings");
    assert!(app.settings_open());
}

#[test]
fn close_tab_acts_on_the_open_tab_and_waits_without_one() {
    let mut app = signed_in();
    let tabs = app.opened.clone();
    menubar::choose(&mut app, "menu-CloseSession");
    assert_eq!(app.opened, tabs, "with no tab open the item does nothing");
    intents::frame(&mut app, FrameIntent::SelectSession(session(4)));
    assert!(app.opened.contains(&session(4)));
    menubar::choose(&mut app, "menu-CloseSession");
    assert!(!app.opened.contains(&session(4)));
}

#[test]
fn the_bars_keys_step_between_menus_and_close_them() {
    let mut app = signed_in();
    assert!(
        !menubar::key(&mut app, &KeyEvent::from(Key::Right)),
        "with no menu open the arrows are not the bar's"
    );
    app.menubar = Some("file".to_owned());
    assert!(menubar::key(&mut app, &KeyEvent::from(Key::Right)));
    assert_eq!(app.menubar.as_deref(), Some("view"));
    assert!(menubar::key(&mut app, &KeyEvent::from(Key::Left)));
    assert!(menubar::key(&mut app, &KeyEvent::from(Key::Left)));
    assert_eq!(
        app.menubar.as_deref(),
        Some("help"),
        "Left from File wraps to Help"
    );
    assert!(menubar::key(&mut app, &KeyEvent::from(Key::Escape)));
    assert!(app.menubar.is_none());
}
