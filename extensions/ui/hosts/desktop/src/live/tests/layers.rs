//! The header's page layers: the pane layer lists the admitted destinations
//! and Details with the current one selected and the inbox's unread badge,
//! Back and Forward lead it and Close trails it; Settings' sections are the
//! centre layer at Regular only; and a tab's key opens its destination in
//! the pane or changes the settings section.

use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::frame::work::{DestinationView, WorkSubject};
use systemprompt_ui_views::frame::{FrameIntent, PANE_DETAILS, SizeClass};
use systemprompt_ui_views::settings::SettingsSection;

use super::super::destinations::notifications::NoticeEvent;
use super::super::destinations::{brain, drive, notifications, unread_count};
use super::super::settings::SETTINGS_ID;
use super::super::tour_states_inbox::{inbox_of, notice};
use super::super::work::shows;
use super::super::{Event, LiveApp, intents, layers};
use super::work_pane::open_session;

fn admitting() -> LiveApp {
    let mut app = open_session();
    app.on(Event::Enabled(Some(vec![
        drive::ID.to_owned(),
        brain::ID.to_owned(),
        notifications::ID.to_owned(),
    ])));
    app.take_effects();
    app
}

fn keys(app: &LiveApp) -> Vec<(String, bool)> {
    let t = current().tokens(false);
    layers::pane(app, t, SizeClass::Regular)
        .map(|layer| {
            layer
                .tabs
                .into_iter()
                .map(|tab| (tab.key, tab.selected))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_pane_layer_lists_the_admitted_destinations_and_details() {
    let mut app = admitting();
    let t = current().tokens(false);
    assert!(
        layers::pane(&app, t, SizeClass::Regular).is_none(),
        "a closed pane has no layer"
    );
    intents::frame(&mut app, FrameIntent::OpenDestination(drive::ID.to_owned()));
    assert_eq!(
        keys(&app),
        [
            ("pane.drive".to_owned(), true),
            ("pane.brain".to_owned(), false),
            ("pane.notifications".to_owned(), false),
            (PANE_DETAILS.to_owned(), false),
        ],
        "governance is not admitted, so it has no tab"
    );
    let Some(layer) = layers::pane(&app, t, SizeClass::Regular) else {
        panic!("an open pane has a layer");
    };
    assert_eq!(layer.lead.len(), 2, "Back and Forward");
    assert_eq!(layer.trail.len(), 1, "a list binds nothing, so only Close");
    let inbox = layer
        .tabs
        .iter()
        .find(|tab| tab.key == "pane.notifications")
        .map(|tab| tab.badge);
    let unread = unread_count(&app);
    assert_eq!(inbox, Some((unread > 0).then_some(unread)));
    assert!(
        layer
            .tabs
            .iter()
            .filter(|tab| tab.key != "pane.notifications")
            .all(|tab| tab.badge.is_none())
    );
}

#[test]
fn selecting_a_pane_tab_opens_it_in_the_pane() {
    let mut app = admitting();
    layers::select(&mut app, "pane.drive");
    assert!(app.work.side.open);
    assert!(shows(&app, DestinationView::Drive));
    layers::select(&mut app, "pane.brain");
    assert!(shows(&app, DestinationView::Brain));
    assert!(keys(&app).contains(&("pane.brain".to_owned(), true)));
    layers::select(&mut app, PANE_DETAILS);
    assert!(matches!(
        app.work.pane.current(),
        Some(WorkSubject::SessionDetails { .. })
    ));
    assert!(keys(&app).contains(&(PANE_DETAILS.to_owned(), true)));
    layers::select(&mut app, "pane.governance");
    assert!(
        !shows(&app, DestinationView::Governance),
        "an unadmitted destination takes no press"
    );
}

#[test]
fn the_settings_sections_are_the_centre_layer_and_a_tab_changes_the_section() {
    let mut app = admitting();
    let t = current().tokens(false);
    assert!(layers::centre(&app, t, SizeClass::Regular).is_none());
    intents::frame(
        &mut app,
        FrameIntent::OpenDestination(SETTINGS_ID.to_owned()),
    );
    assert!(layers::centre(&app, t, SizeClass::Compact).is_none());
    let Some(layer) = layers::centre(&app, t, SizeClass::Regular) else {
        panic!("Settings has a centre layer at Regular");
    };
    assert_eq!(
        layer
            .tabs
            .first()
            .map(|tab| (tab.key.as_str(), tab.selected)),
        Some(("settings.account", true))
    );
    layers::select(&mut app, "settings.appearance");
    assert!(app.settings_open());
    assert_eq!(app.settings.section, Some(SettingsSection::Appearance));
    let Some(layer) = layers::centre(&app, t, SizeClass::Regular) else {
        panic!("Settings has a centre layer at Regular");
    };
    let selected: Vec<_> = layer
        .tabs
        .iter()
        .filter(|tab| tab.selected)
        .map(|tab| tab.key.clone())
        .collect();
    assert_eq!(selected, ["settings.appearance"]);
    layers::select(&mut app, "settings.nothing");
    assert_eq!(app.settings.section, Some(SettingsSection::Appearance));
}

fn inbox_badge(app: &LiveApp) -> Option<Option<usize>> {
    let t = current().tokens(false);
    layers::pane(app, t, SizeClass::Regular).and_then(|layer| {
        layer
            .tabs
            .into_iter()
            .find(|tab| tab.key == "pane.notifications")
            .map(|tab| tab.badge)
    })
}

#[test]
fn the_inbox_tab_badge_is_the_unread_count_and_absent_at_zero() {
    let mut app = admitting();
    intents::frame(&mut app, FrameIntent::OpenDestination(drive::ID.to_owned()));
    let two = vec![
        notice(1, false).unwrap_or_else(|e| panic!("{e}")),
        notice(2, false).unwrap_or_else(|e| panic!("{e}")),
    ];
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(two))));
    assert_eq!(unread_count(&app), 2);
    assert_eq!(inbox_badge(&app), Some(Some(2)));
    let read = vec![
        notice(1, true).unwrap_or_else(|e| panic!("{e}")),
        notice(2, true).unwrap_or_else(|e| panic!("{e}")),
    ];
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(read))));
    assert_eq!(inbox_badge(&app), Some(None));
}
