//! The open document's layout in the host: the index follows a drag and is
//! written to the window file once the drag settles, the layout is read
//! back when the window opens, and a window file from before the panes were
//! kept opens as it always did.

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::drive::workspace::{WorkspaceIntent, WorkspaceReport};

use super::super::drive::ui::{SavedPanes, workspace_intent, workspace_report};
use super::super::{Effect, LiveApp, Prefs, Start};
use super::account;
use super::drive_desks::{browsing_as, settle};

fn saved(app: &mut LiveApp) -> Vec<SavedPanes> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::SavePrefs(prefs) => Some(prefs.drive_panes),
            _ => None,
        })
        .collect()
}

fn app() -> LiveApp {
    browsing_as("markdown", "text/markdown", "owner")
}

#[test]
fn the_index_follows_a_drag_and_is_written_once_when_it_settles() {
    let mut app = app();
    workspace_report(&mut app, WorkspaceReport::ResizeOutline(260));
    settle(&mut app);
    assert_eq!(app.drive.ui.workspace.panes.outline_width, Some(260));
    assert!(saved(&mut app).is_empty(), "nothing is written mid drag");
    workspace_report(&mut app, WorkspaceReport::ResizeOutline(280));
    workspace_report(&mut app, WorkspaceReport::SettleOutline);
    settle(&mut app);
    let written = saved(&mut app);
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].outline_width, Some(280));
    settle(&mut app);
    assert!(
        saved(&mut app).is_empty(),
        "the same layout is written once"
    );
}

#[test]
fn hiding_the_index_the_drawer_or_the_marks_is_kept() {
    let mut app = app();
    for intent in [WorkspaceIntent::ToggleOutline, WorkspaceIntent::ToggleMarks] {
        workspace_intent(&mut app, intent);
        settle(&mut app);
    }
    let written = saved(&mut app);
    assert_ne!(written, Vec::new());
    let last = written[written.len() - 1];
    assert!(!last.outline && !last.marks && last.drawer);
}

#[test]
fn the_layout_is_read_back_when_the_window_opens() {
    let kept = SavedPanes {
        outline: false,
        drawer: true,
        marks: false,
        outline_width: Some(260),
        drawer_width: Some(480),
    };
    let app = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        prefs: Prefs {
            drive_panes: kept,
            ..Prefs::default()
        },
        ..Start::default()
    });
    let panes = app.drive.ui.workspace.panes;
    assert!(!panes.outline && !panes.marks && panes.drawer);
    assert_eq!(panes.outline_width, Some(260));
    assert_eq!(app.drive.ui.workspace.saved(), kept);
    assert_eq!(app.prefs().drive_panes, kept);
}

#[test]
fn a_window_file_from_before_the_panes_were_kept_opens_at_the_defaults() {
    let older: Prefs = serde_json::from_str(r#"{"window":null,"project":null,"model":null}"#)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(older.drive_panes, SavedPanes::default());
    let written = serde_json::to_string(&older).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        !written.contains("drive_panes"),
        "a default layout writes no key"
    );
}

#[test]
fn the_palette_opens_and_closes_the_contents_flyout_through_the_host() {
    use systemprompt_ui_views::components::locale::Locale;
    use systemprompt_ui_views::drive::workspace::workspace_bindings;
    let mut app = app();
    let table = workspace_bindings(Locale::En);
    let reach = |wanted: &WorkspaceIntent| {
        table
            .iter()
            .filter_map(|b| b.intent(None))
            .find(|i| i == wanted)
            .unwrap_or_else(|| panic!("{wanted:?} is not in the palette"))
    };
    workspace_intent(&mut app, reach(&WorkspaceIntent::OpenOutline));
    assert!(app.drive.ui.workspace.panes.over);
    workspace_intent(&mut app, reach(&WorkspaceIntent::CloseOutline));
    assert!(!app.drive.ui.workspace.panes.over);
}
