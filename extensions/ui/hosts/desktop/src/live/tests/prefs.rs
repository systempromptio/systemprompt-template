//! What the window saves when it quits and reads when it opens: the frame,
//! the sidebar and the working pane, the open session, the project and the
//! model, the minimum
//! size a saved frame opens at, and a missing or corrupt file read as a
//! first launch, and the layout read back whole or, from an older file,
//! at its defaults.

use std::path::{Path, PathBuf};

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_screens::window_restore::{MIN_HEIGHT, MIN_WIDTH, Rect};
use systemprompt_ui_views::frame::work::WorkIntent;
use systemprompt_ui_views::frame::{FrameIntent, LayoutPrefs, TimelineWidth};
use systemprompt_ui_views::pickers::PickerIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::layout::{SavedLayout, SavedWidth};
use super::super::paths::LivePaths;
use super::super::prefs::{FIRST_SIZE, first_window};
use super::super::work::WorkRestore;
use super::super::{Event, LiveApp, Prefs, Start, intents};
use super::{account, session, signed_in};

fn sized(size: (f32, f32), expected: (f32, f32)) -> bool {
    (size.0 - expected.0).abs() < f32::EPSILON && (size.1 - expected.1).abs() < f32::EPSILON
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-prefs-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn relaunch(prefs: Prefs) -> LiveApp {
    LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs,
        default_instance: None,
        ..Start::default()
    })
}

#[test]
fn a_missing_file_opens_as_a_first_launch() {
    let prefs = Prefs::load(&scratch("missing").join("desktop-window.json"));
    assert_eq!(prefs, Prefs::default());
    assert!(sized(prefs.size(), FIRST_SIZE));
    assert!(!prefs.maximised());
    let app = relaunch(prefs);
    assert_eq!(app.window, first_window());
    assert!(app.sidebar_open());
    assert!(app.restore.is_none());
    assert!(app.model.is_none());
    assert_eq!(app.recent_models.len(), 0);
}

#[test]
fn a_corrupt_file_opens_as_a_first_launch() {
    let path = scratch("corrupt").join("desktop-window.json");
    std::fs::write(&path, b"{ not json").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(Prefs::load(&path), Prefs::default());
}

#[test]
fn a_file_from_before_the_recent_models_still_loads() {
    let path = scratch("older").join("desktop-window.json");
    std::fs::write(
        &path,
        br#"{"window":null,"project":"/work/acme","model":"claude-sonnet"}"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let prefs = Prefs::load(&path);
    assert_eq!(prefs.project, Some(PathBuf::from("/work/acme")));
    assert_eq!(prefs.model.as_deref(), Some("claude-sonnet"));
    assert_eq!(prefs.recent_models.len(), 0);
    assert_eq!(prefs.layout, SavedLayout::default());
    assert_eq!(LayoutPrefs::from(prefs.layout), LayoutPrefs::default());
}

#[test]
fn a_file_with_part_of_the_layout_keeps_the_rest_at_its_default() {
    let path = scratch("partial-layout").join("desktop-window.json");
    std::fs::write(
        &path,
        br#"{"window":null,"project":null,"model":null,"layout":{"tabs":"side","wrap_code":false}}"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    // Why: a file from before the sidebar still names a tab layout, which is
    // passed over; the rest of the layout reads as written or as its default.
    let layout = LayoutPrefs::from(Prefs::load(&path).layout);
    assert!(!layout.wrap_code);
    assert_eq!(layout.timeline, TimelineWidth::Comfortable);
    assert!(layout.collapse_long_messages && layout.show_agent);
}

#[test]
fn the_saved_layout_converts_both_ways_whole() {
    let chosen = LayoutPrefs {
        timeline: TimelineWidth::Wide,
        collapse_long_messages: false,
        wrap_code: true,
        show_agent: false,
    };
    assert_eq!(LayoutPrefs::from(SavedLayout::from(chosen)), chosen);
}

#[test]
fn what_is_saved_reads_back_whole_and_leaves_no_temporary_file() {
    let dir = scratch("round-trip");
    let path = dir.join("desktop-window.json");
    let mut window = first_window();
    window.maximised = true;
    window.route = Some(session(1).as_str().to_owned());
    let prefs = Prefs {
        window: Some(window),
        project: Some(PathBuf::from("/work/acme")),
        model: Some("claude-sonnet".to_owned()),
        recent_models: vec!["claude-sonnet".to_owned(), "claude-haiku".to_owned()],
        recent_projects: Vec::new(),
        tabs: vec![session(1).as_str().to_owned()],
        scheme: super::super::prefs::SavedScheme::Dark,
        language: Some("nl".to_owned()),
        drive_panes: super::super::drive::ui::SavedPanes::default(),
        sidebar: super::super::prefs::SavedSidebar(vec!["brain".to_owned(), "drive".to_owned()]),
        work: Some(WorkRestore {
            pane_open: true,
            pane_width: 520.0,
            ..WorkRestore::default()
        }),
        inspector: false,
        layout: SavedLayout {
            timeline: SavedWidth::Focused,
            collapse_long_messages: false,
            wrap_code: false,
            show_agent: false,
            chat_size: super::super::layout::SavedChatSize::default(),
        },
        look: super::super::look::SavedLook {
            zoom: 125,
            reduce_motion: super::super::look::SavedMotion::On,
            follow_up: super::super::look::SavedFollowUp::Queue,
        },
        update: super::super::update::SavedUpdate {
            auto_download: false,
            release_notes: false,
            last_seen: Some("0.87.0".to_owned()),
            ..super::super::update::SavedUpdate::default()
        },
    };
    prefs.save(&path).unwrap_or_else(|e| panic!("{e}"));
    prefs.save(&path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(Prefs::load(&path), prefs);
    assert!(prefs.maximised());
    let names: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{e}"))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(names, vec![path]);
}

#[test]
fn a_saved_frame_below_the_minimum_opens_at_the_minimum() {
    let mut window = first_window();
    window.frame = Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
    };
    let small = Prefs {
        window: Some(window.clone()),
        ..Prefs::default()
    };
    assert!(sized(small.size(), (MIN_WIDTH, MIN_HEIGHT)));
    window.frame = Rect {
        x: 40.0,
        y: 40.0,
        width: 1600.0,
        height: 1000.0,
    };
    let large = Prefs {
        window: Some(window),
        ..Prefs::default()
    };
    assert!(sized(large.size(), (1600.0, 1000.0)));
}

#[test]
fn a_relaunch_takes_back_the_sidebar_the_project_and_the_models() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::Work(WorkIntent::ToggleSidebar));
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef("claude-haiku".to_owned())),
    );
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef("claude-sonnet".to_owned())),
    );
    let prefs = app.prefs();
    assert_eq!(prefs.project, Some(PathBuf::from("/work/acme")));
    assert!(prefs.window.as_ref().is_some_and(|w| w.route.is_none()));
    let again = relaunch(prefs);
    assert!(!again.sidebar_open());
    assert!(!again.work.sidebar.open);
    assert_eq!(again.model.as_deref(), Some("claude-sonnet"));
    assert_eq!(
        again.recent_models,
        vec!["claude-sonnet".to_owned(), "claude-haiku".to_owned()]
    );
}

#[test]
fn a_saved_route_that_is_not_a_session_restores_nothing() {
    let mut window = first_window();
    window.route = Some("settings".to_owned());
    let app = relaunch(Prefs {
        window: Some(window),
        ..Prefs::default()
    });
    assert!(app.restore.is_none());
}

#[test]
fn a_saved_model_the_instance_no_longer_offers_is_dropped() {
    let mut app = relaunch(Prefs {
        model: Some("claude-retired".to_owned()),
        ..Prefs::default()
    });
    assert_eq!(app.model.as_deref(), Some("claude-retired"));
    // Why: the empty list before the first sync says nothing about it.
    app.on(Event::Models(Vec::new()));
    assert_eq!(app.model.as_deref(), Some("claude-retired"));
    let offered = serde_json::from_value(serde_json::json!({
        "id": "claude-current",
        "name": "Claude Current",
        "protocol": "messages",
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    app.on(Event::Models(vec![offered]));
    assert!(app.model.is_none());
    assert!(app.models_loaded);
}

#[test]
fn the_window_file_sits_in_state_beside_the_accounts() {
    let paths = LivePaths::under(PathBuf::from("/data/harness"), PathBuf::from("/home/me"));
    let state = Path::new("/data/harness/state");
    assert_eq!(paths.window_file(), state.join("desktop-window.json"));
    assert_eq!(paths.accounts_file(), state.join("accounts.json"));
    assert_eq!(
        paths.store_file(),
        Path::new("/data/harness/data/sessions.db")
    );
}

#[test]
fn a_window_file_without_pins_opens_on_the_default_pins() {
    let prefs: Prefs = serde_json::from_str("{}").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(prefs.sidebar, super::super::prefs::SavedSidebar::default());
    let app = LiveApp::new(Start {
        prefs: Prefs {
            sidebar: super::super::prefs::SavedSidebar(vec!["seo".to_owned()]),
            ..Prefs::default()
        },
        ..Start::default()
    });
    assert_eq!(app.prefs().sidebar.0, ["seo"]);
}
