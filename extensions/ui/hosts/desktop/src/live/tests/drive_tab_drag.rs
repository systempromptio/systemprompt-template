//! A document tab dragged in a strip that overflows: the drag list's indices
//! are the shown tabs', so the tab dropped is the one the person held.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::tabs::{DocTab, DocTabKind};

use super::super::drive::ui::tab_moved;
use super::signed_in;

const TABS: usize = 40;

fn id(n: usize) -> DocumentId {
    DocumentId::new(format!("7d1c2b3a-4e5f-4a6b-8c7d-{n:012x}"))
}

#[test]
fn a_dragged_tab_past_the_overflow_is_the_one_moved() {
    let mut app = signed_in();
    app.drive.ui.tabs.tabs = (0..TABS)
        .map(|n| DocTab {
            id: id(n),
            title: format!("Doc {n}"),
            kind: DocTabKind::Text,
        })
        .collect();
    let last = id(TABS - 1);
    app.drive.ui.tabs.selected = Some(last.clone());
    let t = current().tokens(false);
    let size = SizeClass::from_width(app.window.frame.width);
    let width = app.work.side.width.max(app.window.frame.width / 2.0);
    let (shown, _) = app.drive.ui.tabs.split(t, (width, size));
    assert!(shown.len() >= 2 && shown.len() < TABS, "{shown:?}");
    assert_eq!(shown.last(), Some(&(TABS - 1)));
    tab_moved(&mut app, shown.len() - 1, 0);
    assert_eq!(app.drive.ui.tabs.tabs.first().map(|t| &t.id), Some(&last));
}
