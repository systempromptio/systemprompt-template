//! A comment mark pressed, a thread chosen in the drawer, and the popup put
//! away: a mark opens its thread in the popup at its paragraph, or, with
//! the drawer showing Comments, selects it there instead of opening a
//! second surface.

use systemprompt_ui_sections::drive::model::CommentFilter as Filter;
use systemprompt_ui_sections::drive::{DriveIntent as I, dispatch};
use systemprompt_ui_views::components::anchored_popover::Anchor;
use systemprompt_ui_views::components::drawer_tabs::DrawerTab;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{LiveApp, work};
use super::workspace;
use super::workspace_layout::{open_id, show_info};

fn comments_shown(app: &LiveApp, centred: bool) -> bool {
    let ui = &app.drive.ui.workspace;
    let on = ui.drawer.tab() == DrawerTab::Comments;
    if centred {
        on && work::centre::side_shown(app)
    } else {
        on && ui.panes.drawer && ui.drawer.is_open()
    }
}

// Why: the drawer opened on its Comments tab, as a thread with no paragraph
// to open beside is shown. The popup holds the window's middle as its spot;
// the view draws it beside the paragraph's margin.
fn thread(app: &mut LiveApp, centred: bool) {
    dispatch(app, I::FilterComments(Filter::Open));
    app.drive.ui.workspace.drawer.select(DrawerTab::Comments);
    if centred {
        work::centre::show_side(app);
    } else {
        show_info(app);
    }
}

pub(super) fn select(app: &mut LiveApp, row: RowRef) {
    app.drive.ui.workspace.selected = Some(row);
}

pub(super) fn close_popup(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    ui.popup.close();
    ui.note = TextEdit::default();
    ui.comment_on = None;
    ui.comment_node = None;
    ui.popup_thread = None;
}

pub(super) fn mark(app: &mut LiveApp, row: RowRef, centred: bool) {
    if comments_shown(app, centred) {
        select(app, row);
        return;
    }
    let Some((id, name)) = open_id(app) else {
        return;
    };
    let paragraph = workspace::document(app, &id, &name)
        .threads
        .list()
        .iter()
        .find(|th| th.id == row)
        .and_then(systemprompt_ui_views::drive::workspace::DocThread::paragraph);
    let Some(paragraph) = paragraph else {
        select(app, row);
        thread(app, centred);
        return;
    };
    close_popup(app);
    let frame = app.window.frame;
    let at = Anchor {
        x: frame.width / 2.0,
        y: frame.height / 2.0,
        w: f32::default(),
        h: f32::default(),
    };
    let ui = &mut app.drive.ui.workspace;
    ui.comment_on = Some(paragraph);
    ui.popup_thread = Some(row.clone());
    ui.selected = Some(row);
    ui.popup.offer(at);
}
