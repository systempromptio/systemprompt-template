//! The three columns (F-D30): a destination opens in the working pane while
//! the session stays in the centre, a document opened from the Drive's list
//! is pushed over it and binds the conversation, Escape goes back and then
//! closes, the side chords toggle and are saved, the open sessions drive
//! Ctrl+Tab, Settings is a whole page with no pane, a narrow window hides a
//! side by the fit and gives it back on widening, and a resize is saved.

use systemprompt_device::view::AccountStatus;
use systemprompt_harness::client::screen::governance::SyncLine;
use systemprompt_models::documents::client::DriveListing;
use systemprompt_models::work::WorkContext;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::col;
use systemprompt_ui_views::drive::DriveIntent;
use systemprompt_ui_views::frame::work::{DestinationView, Shown, WorkIntent, WorkSubject};
use systemprompt_ui_views::frame::{
    FrameIntent, FrameOffers, SizeClass, TitleBarStatus, frame_key,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::drive::{self, DriveEffect, DriveEvent};
use super::super::drive::keys_of;
use super::super::effect::Listed;
use super::super::shell::{Shell, parts};
use super::super::work::{self, WorkEffect};
use super::super::{Effect, Event, LiveApp, Page, Start, intents};
use super::sessions::row;
use super::work_pane::{DOCUMENT, open_session};
use super::{account, session};

fn listing() -> DriveListing {
    serde_json::from_value(serde_json::json!({
        "folders": [],
        "documents": [{
            "id": DOCUMENT,
            "name": "Plan.md",
            "format": "markdown",
            "mime_type": "text/markdown",
            "head_revision_id": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f",
            "owner_user_id": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a",
            "created_at": "2026-01-01T00:00:00Z",
            "updated_at": "2026-01-01T00:00:00Z",
            "size_bytes": 12,
            "my_access": "owner"
        }],
        "next_cursor": null
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

// Why: a session open in the centre and the Drive's list in the pane,
// its first page read.
fn drive_beside() -> LiveApp {
    let mut app = open_session();
    app.on(Event::Enabled(Some(vec![drive::ID.to_owned()])));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(drive::ID.to_owned()));
    let generation = app
        .take_effects()
        .into_iter()
        .find_map(|e| match e {
            Effect::Drive(DriveEffect::Documents { generation, .. }) => Some(generation),
            _ => None,
        })
        .unwrap_or_else(|| panic!("the list was read"));
    app.on(Event::Drive(DriveEvent::Documents {
        generation,
        result: Ok(listing()),
    }));
    app.take_effects();
    app
}

fn press(app: &mut LiveApp, spec: &str) {
    for ev in keys_of(&format!(r#"{{"chord": "{spec}"}}"#)) {
        frame_key(app, &ev, FrameOffers::ALL, intents::frame);
    }
}

fn relaunch(app: &LiveApp) -> LiveApp {
    LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs: app.prefs(),
        ..Start::default()
    })
}

#[test]
fn opening_a_destination_keeps_the_session_in_the_centre_and_opens_the_pane_on_its_list() {
    let app = drive_beside();
    assert_eq!(app.current(), Some(&session(3)));
    assert_eq!(app.page, Page::Session);
    assert!(app.work.side.open);
    assert_eq!(
        app.work.pane.current(),
        Some(&WorkSubject::Destination(DestinationView::Drive))
    );
    assert!(drive::is_open(&app));
}

#[test]
fn opening_a_document_from_the_drive_list_pushes_it_and_binds() {
    let mut app = drive_beside();
    drive::intent(
        &mut app,
        DriveIntent::Open(RowRef(format!("doc:{DOCUMENT}"))),
    );
    assert!(
        matches!(app.work.pane.current(), Some(WorkSubject::Document { id, title }) if id == DOCUMENT && title == "Plan.md")
    );
    assert!(app.work.pane.can_back());
    let effects = app.take_effects();
    assert!(effects.iter().any(|e| matches!(
        e,
        Effect::Work(WorkEffect::BindWork { session: s, context: Some(WorkContext::Document { .. }) }) if *s == session(3)
    )));
    assert!(drive::is_open(&app), "a document is the Drive's own detail");
}

#[test]
fn escape_in_the_pane_goes_back_then_closes() {
    let mut app = drive_beside();
    drive::intent(
        &mut app,
        DriveIntent::Open(RowRef(format!("doc:{DOCUMENT}"))),
    );
    work::leave(&mut app);
    assert_eq!(
        app.work.pane.current(),
        Some(&WorkSubject::Destination(DestinationView::Drive))
    );
    assert!(app.work.side.open);
    work::leave(&mut app);
    assert!(app.work.pane.is_empty());
    assert!(!app.work.side.open);
    assert_eq!(
        app.current(),
        Some(&session(3)),
        "the conversation is untouched"
    );
}

#[test]
fn mod_b_and_mod_i_toggle_the_sides_and_are_saved() {
    let mut app = open_session();
    assert!(app.work.sidebar.open);
    assert!(!app.work.side.open);
    press(&mut app, "Mod+B");
    press(&mut app, "Mod+I");
    assert!(!app.work.sidebar.open);
    assert!(app.work.side.open);
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::SavePrefs(_)))
    );
    let again = relaunch(&app);
    assert!(!again.work.sidebar.open);
    assert!(!again.sidebar_open());
    assert!(again.work.side.open);
    press(&mut app, "Mod+I");
    assert!(!app.work.side.open);
}

#[test]
fn the_open_session_list_drives_ctrl_tab() {
    let mut app = open_session();
    app.on(Event::Sessions(Ok(Listed {
        roots: vec![row(1, 10), row(2, 20), row(3, 30)],
        children: Vec::new(),
    })));
    intents::frame(&mut app, FrameIntent::SelectSession(session(1)));
    let order: Vec<_> = app.open_sessions(None).into_iter().map(|o| o.id).collect();
    assert_eq!(order, vec![session(3), session(1)]);
    press(&mut app, "Ctrl+Tab");
    assert_eq!(app.current(), Some(&session(3)));
    press(&mut app, "Ctrl+Tab");
    assert_eq!(app.current(), Some(&session(1)));
    press(&mut app, "Ctrl+Shift+Tab");
    assert_eq!(app.current(), Some(&session(3)));
}

#[test]
fn settings_is_a_whole_page_with_no_pane() {
    let mut app = drive_beside();
    intents::frame(&mut app, FrameIntent::OpenInstance);
    assert!(app.settings_open());
    let t = current().tokens(false);
    let listed = app.destinations();
    let status = TitleBarStatus {
        locale: systemprompt_ui_views::components::locale::Locale::En,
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
        width: 1400.0,
        caption_trailing: 0.0,
    };
    let mut layer = Vec::new();
    let drawn = parts(&app, t, SizeClass::from_width(1400.0), shell, &mut layer);
    assert!(drawn.full_page);
    assert!(drawn.pane.is_none());
    assert!(
        app.work.side.open,
        "the pane comes back beside the conversation"
    );
}

#[test]
fn a_narrow_window_hides_a_side_by_the_fit_and_widening_restores_it() {
    let mut app = open_session();
    work::work(&mut app, WorkIntent::TogglePane);
    let wide = work::view::fitted(&app, 1400.0);
    assert!(matches!(
        (wide.sidebar, wide.pane),
        (Shown::Docked(_), Shown::Docked(_))
    ));
    let narrow = work::view::fitted(&app, 900.0);
    assert_eq!(
        narrow.sidebar,
        Shown::Hidden,
        "the side opened longest ago gives way"
    );
    assert!(matches!(narrow.pane, Shown::Docked(_)));
    assert!(app.work.sidebar.open, "hidden is not closed");
    let again = work::view::fitted(&app, 1400.0);
    assert!(matches!(
        (again.sidebar, again.pane),
        (Shown::Docked(_), Shown::Docked(_))
    ));
}

#[test]
fn a_resize_is_committed_and_saved() {
    let mut app = open_session();
    work::work(&mut app, WorkIntent::ResizePane(500.0));
    work::work(&mut app, WorkIntent::ResizeSidebar(300.0));
    let saved = app.take_effects().into_iter().rev().find_map(|e| match e {
        Effect::SavePrefs(prefs) => prefs.work,
        _ => None,
    });
    let saved = saved.unwrap_or_else(|| panic!("the widths were saved"));
    assert!((saved.pane_width - 500.0).abs() < f32::EPSILON);
    assert!((saved.sidebar_width - 300.0).abs() < f32::EPSILON);
    assert!((app.window.sidebar.width - 300.0).abs() < f32::EPSILON);
    let again = relaunch(&app);
    assert!((again.work.side.width - 500.0).abs() < f32::EPSILON);
    assert!((again.work.sidebar.width - 300.0).abs() < f32::EPSILON);
}
