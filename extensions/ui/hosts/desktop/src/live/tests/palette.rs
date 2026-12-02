//! The command palette: it opens on its chord, lists the frame's commands
//! with the host's own entries, and a choice runs its action and closes it.
//! A destination the instance refuses is listed with its reason and opens
//! nothing.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_ui_views::frame::{FrameIntent, FrameOffers};
use systemprompt_ui_views::pickers::PickerKind;
use systemprompt_ui_views::settings::{SettingsSection, ThemeChoice};

use super::super::destinations::notifications;
use super::super::{Effect, Event, intents, palette};
use super::{app, signed_in};

fn ids(app: &super::super::LiveApp) -> Vec<String> {
    palette::entries(app, FrameOffers::ALL, &app.destinations())
        .into_iter()
        .map(|entry| entry.id)
        .collect()
}

#[test]
fn the_palette_opens_on_its_intent_and_lists_the_window_s_actions() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenPalette);
    assert!(app.palette.is_open());
    let listed = ids(&app);
    for id in [
        "NewSession",
        "ToggleSidebar",
        "ToggleInspector",
        "OpenProjectSwitcher",
        "OpenDestination:settings",
        "PickModel",
        "Settings:account",
        "Settings:permissions",
        "Theme:light",
        "Theme:dark",
        "SignOut",
        "Quit",
    ] {
        assert!(listed.iter().any(|l| l == id), "{id} is not listed");
    }
}

#[test]
fn the_pane_s_entries_are_listed_while_it_holds_a_subject_and_move_it() {
    let mut app = signed_in();
    assert!(!ids(&app).iter().any(|id| id == "Work:Back"));
    palette::run(&mut app, "ToggleInspector");
    assert!(app.work.side.open);
    app.on(Event::Enabled(Some(vec![notifications::ID.to_owned()])));
    super::super::work::open_in_pane(
        &mut app,
        systemprompt_ui_views::frame::work::DestinationView::Inbox,
    );
    assert!(notifications::is_open(&app));
    for id in ["Work:Back", "Work:Forward", "Work:Close"] {
        assert!(ids(&app).iter().any(|l| l == id), "{id} is not listed");
    }
    palette::run(&mut app, "Work:Close");
    assert!(!app.work.side.open);
    assert!(app.work.pane.is_empty());
    palette::run(&mut app, "ToggleSidebar");
    assert!(!app.work.sidebar.open);
}

#[test]
fn a_refused_destination_is_listed_with_its_reason_and_opens_nothing() {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec!["governance".to_owned()])));
    app.take_effects();
    let id = format!("OpenDestination:{}", notifications::ID);
    let entries = palette::entries(&app, FrameOffers::ALL, &app.destinations());
    let inbox = entries.iter().find(|e| e.id == id);
    assert!(
        inbox.is_some_and(|e| e.unavailable.as_deref().is_some_and(|why| !why.is_empty())),
        "{entries:?}"
    );
    palette::run(&mut app, &id);
    assert!(!notifications::is_open(&app));
    assert!(app.work.pane.is_empty());
}

#[test]
fn an_admitted_destination_is_listed_with_its_chord() {
    let mut app = signed_in();
    app.on(Event::Enabled(Some(vec![notifications::ID.to_owned()])));
    let id = format!("OpenDestination:{}", notifications::ID);
    let entries = palette::entries(&app, FrameOffers::ALL, &app.destinations());
    let inbox = entries.iter().find(|e| e.id == id);
    assert!(
        inbox.is_some_and(|e| e.unavailable.is_none() && e.keybind.is_some()),
        "{entries:?}"
    );
}

#[test]
fn a_signed_out_window_lists_no_account_entries() {
    let app = app(AccountsSnapshot::default());
    let listed = ids(&app);
    assert!(!listed.iter().any(|l| l == "SignOut" || l == "PickModel"));
    assert!(listed.iter().any(|l| l == "Quit"));
}

#[test]
fn a_palette_dismissed_without_a_choice_returns_focus_to_the_composer() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenPalette);
    app.take_effects();
    app.palette.close();
    palette::dismissed(&mut app);
    assert!(!app.palette.is_open());
    assert!(matches!(&app.take_effects()[..], [Effect::FocusInput]));
}

#[test]
fn a_chosen_entry_runs_its_action_and_closes_the_palette() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenPalette);
    palette::run(&mut app, "Settings:permissions");
    assert!(!app.palette.is_open());
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::Permissions));
    palette::run(&mut app, "Theme:dark");
    assert_eq!(app.settings.theme, ThemeChoice::Dark);
    app.take_effects();
    palette::run(&mut app, "PickModel");
    assert_eq!(app.picker.kind(), Some(PickerKind::Model));
    palette::run(&mut app, "Quit");
    assert!(matches!(&app.take_effects()[..], [Effect::Quit]));
    palette::run(&mut app, "SignOut");
    assert!(matches!(&app.take_effects()[..], [Effect::SignOut(_)]));
}
