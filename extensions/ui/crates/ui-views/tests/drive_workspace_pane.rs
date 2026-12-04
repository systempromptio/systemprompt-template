// The open document in the working pane: a narrow pane gives the editor its
// whole width with the drawer a page behind the menu's Info (never a column
// beside it), one compact bar carries the title, Read and Edit (left to
// the editor's toolbar while an editor is live) and an overflow menu with no
// Back and no side-panel row, and the same document in the centre keeps its
// drawer as a column.

use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, el};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::drive::workspace::{
    DocEditing, DocModeIntent, WorkspaceIntent, WorkspaceParts, drive_workspace_pane,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::drive_workspace_host::{HOST, WorkspaceApp};
use crate::views_support::{BRAND, find, has, run};
use crate::work_support::click;

const PANE: (f32, f32) = (420.0, 800.0);

fn pane(app: &WorkspaceApp, (more, live): (bool, bool)) -> El {
    let t = app.tokens();
    let mut layer = Vec::new();
    let parts = WorkspaceParts {
        drawer: &app.drawer,
        popup: &app.popup,
        note: &app.note,
        reply: &app.reply,
        size: app.size,
        width: app.width,
    };
    let editing = DocEditing {
        can_edit: true,
        editing: live,
        send: |_: &mut WorkspaceApp, _: DocModeIntent| {},
        editor: live.then(|| el().key("test-editor").w_full().h_full()),
        status: None,
    };
    let page = drive_workspace_pane(
        t,
        &app.doc,
        (parts, more),
        HOST,
        (Some(editing), &mut layer),
    );
    root(page, layer)
}

fn closed(app: &WorkspaceApp, _: &mut Cx<WorkspaceApp>) -> El {
    pane(app, (false, true))
}

fn menu_open(app: &WorkspaceApp, _: &mut Cx<WorkspaceApp>) -> El {
    pane(app, (true, true))
}

fn reading(app: &WorkspaceApp, _: &mut Cx<WorkspaceApp>) -> El {
    pane(app, (false, false))
}

// Why: the drawer is a page over the pane when asked for, so a test that
// presses the bar starts with it away.
fn narrow() -> WorkspaceApp {
    let mut app = WorkspaceApp::new(BRAND, false, SizeClass::Compact, PANE);
    app.doc.panes.drawer = false;
    app
}

fn open(
    app: WorkspaceApp,
    view: fn(&WorkspaceApp, &mut Cx<WorkspaceApp>) -> El,
) -> Runtime<WorkspaceApp> {
    run(app, view, PANE, false)
}

#[test]
fn the_editor_in_a_narrow_pane_has_the_panes_whole_width() {
    let mut app = narrow();
    app.doc.panes.drawer = false;
    let rt = open(app, closed);
    let editor = find(&rt, "test-editor");
    assert!(
        editor.rect[2] > PANE.0 * 0.9,
        "the editor is {} wide in a {} pane",
        editor.rect[2],
        PANE.0
    );
    assert!(
        !has(&rt, "workspace-outline"),
        "the contents column stays out of the pane"
    );
}

#[test]
fn the_drawer_in_a_pane_never_takes_a_column_beside_the_editor() {
    let mut app = narrow();
    app.doc.panes.drawer = true;
    let rt = open(app, closed);
    let editor = find(&rt, "test-editor");
    assert!(
        editor.rect[2] > PANE.0 * 0.9,
        "the editor keeps {} of {} with the drawer open",
        editor.rect[2],
        PANE.0
    );
    assert!(
        has(&rt, "workspace-comments"),
        "the drawer is a page over the editor"
    );
}

#[test]
fn the_pane_bar_is_one_compact_row_without_back_or_the_side_panel_toggle() {
    let rt = open(narrow(), closed);
    for gone in [
        "workspace-back",
        "workspace-drawer-toggle",
        "workspace-present",
        "workspace-share",
        "workspace-outline-toggle",
        "workspace-mode-read",
        "workspace-mode",
    ] {
        assert!(!has(&rt, gone), "{gone} is drawn in the pane");
    }
    for kept in ["workspace-title", "workspace-more"] {
        assert!(has(&rt, kept), "{kept} is missing");
    }
    let title = find(&rt, "workspace-title").rect;
    let more = find(&rt, "workspace-more").rect;
    assert!(
        (title[1] - more[1]).abs() < title[3].max(more[3]),
        "title and menu share a row"
    );
}

#[test]
fn the_overflow_menu_offers_info_present_share_and_open_in_the_drive() {
    let mut rt = open(narrow(), menu_open);
    for item in [
        "workspace-more-info",
        "workspace-more-present",
        "workspace-more-share",
        "workspace-more-drive",
    ] {
        assert!(has(&rt, item), "{item} is missing from the menu");
    }
    click(&mut rt, "workspace-more-drive");
    let sent = crate::views_support::read(&mut rt, |a| a.intents.clone());
    assert!(sent.contains(&WorkspaceIntent::OpenInDrive));
}

#[test]
fn the_trigger_asks_the_host_to_toggle_the_menu() {
    let mut rt = open(narrow(), closed);
    click(&mut rt, "workspace-more");
    let sent = crate::views_support::read(&mut rt, |a| a.intents.clone());
    assert!(sent.contains(&WorkspaceIntent::ToggleMore));
}

#[test]
fn while_no_editor_carries_it_the_one_mode_switch_sits_over_the_read_body() {
    let rt = open(narrow(), reading);
    for kept in [
        "editor-mode-bar",
        "workspace-mode-group",
        "workspace-reading",
    ] {
        assert!(has(&rt, kept), "{kept} is missing while reading");
    }
    for gone in ["workspace-mode-read", "workspace-mode", "test-editor"] {
        assert!(!has(&rt, gone), "{gone} is drawn while reading");
    }
}
