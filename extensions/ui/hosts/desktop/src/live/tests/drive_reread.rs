//! The browser's list over a read again: the watch's refresh and a return
//! from a document keep the rows drawn until the answer lands, a row opened
//! leaves the selection, and a part a walk names by an alias is scrolled to
//! under its own key.

use systemprompt_ui_sections::drive::{DriveIntent, dispatch};
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::BrowserIntent;
use systemprompt_ui_views::drive::workspace::WorkspaceIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::super::drive::part_key;
use super::super::drive::ui::{browser_intent, browser_page, follow, workspace_intent};
use super::drive_join::{DOC, answered, browsing, listing};

fn shown(app: &LiveApp) -> (DriveRead, usize) {
    let page = browser_page(app, 1.0);
    (page.read, page.items.len())
}

#[test]
fn a_refresh_keeps_the_rows_drawn_until_its_answer_lands() {
    let mut app = browsing("markdown", "text/markdown");
    assert_eq!(shown(&app), (DriveRead::Ready, 1));
    dispatch(&mut app, DriveIntent::Refresh);
    assert_eq!(shown(&app), (DriveRead::Ready, 1));
    answered(&mut app, listing("markdown", "text/markdown"), Vec::new());
    assert_eq!(shown(&app), (DriveRead::Ready, 1));
}

#[test]
fn a_return_from_a_document_keeps_the_rows_drawn() {
    let mut app = browsing("markdown", "text/markdown");
    browser_intent(&mut app, BrowserIntent::Open(RowRef(DOC.to_owned())));
    workspace_intent(&mut app, WorkspaceIntent::Back);
    follow(&mut app);
    assert_eq!(shown(&app), (DriveRead::Ready, 1));
    answered(&mut app, listing("markdown", "text/markdown"), Vec::new());
    assert_eq!(shown(&app), (DriveRead::Ready, 1));
}

#[test]
fn a_row_opened_from_the_selection_leaves_it() {
    let mut app = browsing("markdown", "text/markdown");
    let row = RowRef(DOC.to_owned());
    browser_intent(&mut app, BrowserIntent::ToggleSelect(row.clone()));
    assert_eq!(browser_page(&app, 1.0).selected, std::slice::from_ref(&row));
    browser_intent(&mut app, BrowserIntent::Open(row));
    assert_eq!(browser_page(&app, 1.0).selected.len(), 0);
    assert!(!app.drive.section.is_selecting());
    workspace_intent(&mut app, WorkspaceIntent::Back);
    assert_eq!(browser_page(&app, 1.0).selected.len(), 0);
}

#[test]
fn a_part_named_by_an_alias_is_scrolled_to_under_its_own_key() {
    let app = browsing("markdown", "text/markdown");
    let row = format!("browser-items-row-{DOC}");
    assert_eq!(part_key(&app, "entry-name-Plan.md"), row);
    assert_eq!(part_key(&app, "document-first"), row);
    assert_eq!(
        part_key(&app, "entry-name-Nowhere.md"),
        "entry-name-Nowhere.md"
    );
    assert_eq!(part_key(&app, "browser-sort"), "browser-sort");
}
