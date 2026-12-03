//! The phase's views joined to the window: the Instances page reached
//! from Settings and as a destination, the welcome over the empty session
//! and the extras' entries in the command palette.

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::settings::SettingsIntent;

use super::super::runner::settle;
use super::super::{Page, accounts, intents, palette, settings_intents, shell_extras};
use super::signed_in;

#[test]
fn switch_instance_in_settings_opens_the_instances_page() {
    let mut app = signed_in();
    settings_intents::apply(&mut app, SettingsIntent::SwitchInstance);
    assert!(accounts::is_open(&app));
    assert!(app.gate.is_none());
}

#[test]
fn the_instances_destination_opens_the_page() {
    let mut app = signed_in();
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(accounts::ID.to_owned()),
    );
    assert_eq!(app.page, Page::Destination(accounts::ID.to_owned()));
}

#[test]
fn the_welcome_shows_over_the_empty_session_and_keeps_its_phrase() {
    let mut app = signed_in();
    app.page = Page::Session;
    settle(&mut app);
    let first = app.shell_extras.hero.showing();
    assert!(first.is_some());
    settle(&mut app);
    assert_eq!(app.shell_extras.hero.showing(), first);
    app.page = Page::Home;
    settle(&mut app);
    assert_eq!(app.shell_extras.hero.showing(), None);
}

#[test]
fn the_palette_lists_the_update_flow_and_runs_its_entry() {
    let mut app = signed_in();
    let entries = shell_extras::palette_entries(&app);
    let open = entries
        .iter()
        .find(|e| e.id.starts_with("UpdateFlow:"))
        .map(|e| e.id.clone());
    assert!(open.is_some());
    assert!(!app.update.flow.open);
    if let Some(id) = open {
        palette::run(&mut app, &id);
    }
    assert!(app.update.flow.open);
}
