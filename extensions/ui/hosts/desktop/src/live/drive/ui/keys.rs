//! The Drive's keys while the window shows it: the open document's
//! workspace, tabs, share panel and live page, else the browser's, then the
//! folder page's.

use systemprompt_ui_views::components::theme::rune::KeyEvent;
use systemprompt_ui_views::drive::browser::browser_bindings;
use systemprompt_ui_views::drive::drive_bindings;
use systemprompt_ui_views::drive::live_page::{LiveIntent, live_bindings};
use systemprompt_ui_views::drive::share::share_bindings;
use systemprompt_ui_views::drive::workspace::{doc_mode_bindings, workspace_bindings};
use systemprompt_ui_views::editor::collab::collab_bindings;
use systemprompt_ui_views::editor::editor_bindings;
use systemprompt_ui_views::frame::page_key as table_key;
use systemprompt_ui_views::frame::work::WorkSubject;
use systemprompt_ui_views::frame::work::tabs::tab_bindings;
use systemprompt_ui_views::sheet::sheet_bindings;
use systemprompt_ui_views::slides::slides_bindings;

use super::super::super::destinations::drive;
use super::super::super::{Effect, LiveApp, work};
use super::super::actions::DriveRequest;
use super::super::edit;
use super::super::sheet::sheet_intent;
use super::workspace::{DocFace, face};
use super::{browser_intents, desks, share, tabs, workspace_intents};

// Why: a live page's prompt waits on the web pane, which this build does
// not join, so only Retry has anything to do: read the document again.
pub(crate) fn live(app: &mut LiveApp, intent: LiveIntent) {
    if intent == LiveIntent::Retry
        && let Some(id) = app.drive.open.as_ref().map(|o| o.id.clone())
    {
        app.push(Effect::DriveAction(DriveRequest::Open(id)));
    }
}

fn document_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    let l = app.locale;
    let live_page = app
        .drive
        .open
        .as_ref()
        .is_some_and(|o| face(app, &o.id) == DocFace::Live);
    let editing = app.drive.ui.edit.live.is_some();
    (app.drive.ui.share.open && table_key(app, ev, &share_bindings(l), share::share))
        || table_key(app, ev, &tab_bindings(l), tabs::tab)
        || (live_page && table_key(app, ev, &live_bindings(l), live))
        || (!live_page
            && table_key(
                app,
                ev,
                &workspace_bindings(l),
                workspace_intents::workspace,
            ))
        || (!live_page && table_key(app, ev, &doc_mode_bindings(l), edit::mode_intent))
        || (editing && table_key(app, ev, &editor_bindings(l), edit::editor_intent))
        || (editing && table_key(app, ev, &collab_bindings(l), edit::collab_intent))
        || (desks::sheet_open(app) && table_key(app, ev, &sheet_bindings(l), sheet_intent))
        || (desks::deck_open(app) && table_key(app, ev, &slides_bindings(l), desks::slides_intent))
}

pub fn page_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    let document = matches!(app.work.pane.current(), Some(WorkSubject::Document { .. }))
        || work::centre::document(app).is_some();
    let l = app.locale;
    if document {
        document_key(app, ev)
    } else {
        table_key(app, ev, &browser_bindings(l), browser_intents::browser)
            || table_key(app, ev, &drive_bindings(), drive::intent)
    }
}
