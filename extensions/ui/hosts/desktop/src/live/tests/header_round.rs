//! The header row's fix round: the pane toggle opens the pane on Home, a
//! whole page that still has the pane beside it, while Settings keeps none;
//! Details draws its own glyph, not the pane toggle's; and Settings'
//! sections each carry a distinct glyph, so a tab that is not selected can
//! draw its glyph alone and every section fits in the centre zone.

use std::collections::HashSet;

use systemprompt_harness::client::screen::governance::SyncLine;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::col;
use systemprompt_ui_views::components::theme::rune_kit::shell as kit_shell;
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{FrameIntent, PANE_DETAILS, SizeClass, TitleBarStatus};

use super::super::settings::SETTINGS_ID;
use super::super::shell::{Shell, parts};
use super::super::{LiveApp, Page, intents, layers, work};
use super::work_pane::open_session;

const WIDE: f32 = 1400.0;

fn drawn(app: &LiveApp) -> (bool, bool) {
    let t = current().tokens(false);
    let listed = app.destinations();
    let status = TitleBarStatus {
        instance: None,
        sync: Some(SyncLine::SignedOut),
        status_open: false,
        switcher: None,
        palette: None,
        window_controls: 0.0,
        pane: Some(app.work.side.open),
        key_review: false,
    };
    let shell = Shell {
        status,
        project: None,
        search: col(),
        destinations: &listed,
        signed_in: true,
        reduced_motion: true,
        width: WIDE,
        caption_trailing: 0.0,
    };
    let mut layer = Vec::new();
    let got = parts(app, t, SizeClass::from_width(WIDE), shell, &mut layer);
    (got.full_page, got.pane.is_some())
}

#[test]
fn the_pane_toggle_opens_the_pane_beside_home() {
    let mut app = open_session();
    intents::frame(&mut app, FrameIntent::OpenHome);
    assert_eq!(app.page, Page::Home);
    assert_eq!(drawn(&app), (true, false), "a closed pane draws nothing");
    work::work(&mut app, WorkIntent::TogglePane);
    assert!(app.work.side.open);
    assert_eq!(
        drawn(&app),
        (true, true),
        "Home is a whole page with the pane beside it"
    );
    let t = current().tokens(false);
    assert!(
        layers::pane(&app, t, SizeClass::Regular).is_some(),
        "the header's trail carries the pane's layer on Home"
    );
    work::work(&mut app, WorkIntent::TogglePane);
    assert!(!app.work.side.open);
    assert_eq!(drawn(&app), (true, false));
}

#[test]
fn settings_still_draws_no_pane_while_it_is_open() {
    let mut app = open_session();
    work::work(&mut app, WorkIntent::TogglePane);
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    assert!(app.settings_open());
    assert_eq!(drawn(&app), (true, false));
    assert!(app.work.side.open, "the pane is only set aside");
}

#[test]
fn details_draws_its_own_glyph_not_the_pane_toggle_s() {
    let mut app = open_session();
    work::work(&mut app, WorkIntent::TogglePane);
    let t = current().tokens(false);
    let Some(layer) = layers::pane(&app, t, SizeClass::Regular) else {
        panic!("an open pane has a layer");
    };
    let details = layer
        .tabs
        .iter()
        .find(|tab| tab.key == PANE_DETAILS)
        .and_then(|tab| tab.glyph)
        .map(|glyph| glyph.name);
    assert!(details.is_some(), "Details has a glyph");
    assert_ne!(details, Some(kit_shell::INSPECTOR.name));
}

#[test]
fn every_settings_section_tab_has_a_glyph_of_its_own() {
    let mut app = open_session();
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    let t = current().tokens(false);
    let Some(layer) = layers::centre(&app, t, SizeClass::Regular) else {
        panic!("Settings has a centre layer at Regular");
    };
    let names: Vec<_> = layer
        .tabs
        .iter()
        .filter_map(|tab| tab.glyph.map(|glyph| glyph.name))
        .collect();
    assert_eq!(names.len(), layer.tabs.len(), "every tab has a glyph");
    let distinct: HashSet<_> = names.iter().collect();
    assert_eq!(distinct.len(), names.len(), "no two sections share a glyph");
    assert_eq!(layer.tabs.iter().filter(|tab| tab.selected).count(), 1);
}
