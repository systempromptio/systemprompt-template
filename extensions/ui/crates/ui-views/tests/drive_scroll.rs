// A browser of 250 documents: the arrows and Page Down walk the table's rows
// and the focused row is scrolled into view, so a row far down the list is on
// screen when focus reaches it.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, TextEdit, col};
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{
    BrowserHost, BrowserInput, BrowserIntent, BrowserItem, BrowserPage, DocType, Owner, Thumb,
    drive_browser,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::fixture::when;
use crate::views_support::{BRAND, REGULAR, find, focused, press, run, settle, tokens};

const ROWS: usize = 250;
const STEPS: usize = 60;
const PAGES: usize = 6;
const PAGE_ROWS: usize = 10;

struct App {
    brand: Embedded,
    page: BrowserPage,
    rename: TextEdit,
    search: TextEdit,
    sent: Vec<BrowserIntent>,
}

const HOST: BrowserHost<App> = BrowserHost {
    send: |app, intent| app.sent.push(intent),
    filters: |app| &mut app.page.filters,
    rename: |app| &mut app.rename,
    search: |app| &mut app.search,
};

fn row_key(i: usize) -> String {
    format!("browser-items-row-doc-{i}")
}

fn page() -> BrowserPage {
    let mut page = BrowserPage::new(DriveRead::Ready, REGULAR.0);
    page.items = (0..ROWS)
        .map(|i| BrowserItem {
            id: RowRef(format!("doc-{i}")),
            name: format!("Meeting notes {i:04}"),
            kind: DocType::Markdown,
            owner: Owner::Me,
            access: None,
            modified: when(3_600_000),
            trashed: false,
            can_edit: true,
            can_trash: true,
            thumb: Thumb::None,
            editors: Vec::new(),
        })
        .collect();
    page
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, false);
    let input = BrowserInput {
        rename: &app.rename,
        search: &app.search,
        thumb: &|_| None,
    };
    let mut layer = Vec::new();
    let page = drive_browser(t, (&app.page, &input), HOST, SizeClass::Regular, &mut layer);
    col()
        .key("host")
        .w_full()
        .h_full()
        .child(page)
        .children(layer)
}

#[test]
fn the_arrows_keep_the_focused_row_in_view() {
    let app = App {
        brand: BRAND,
        page: page(),
        rename: TextEdit::default(),
        search: TextEdit::default(),
        sent: Vec::new(),
    };
    let mut rt = run(app, view, REGULAR, false);
    settle(&mut rt);
    let first = row_key(0);
    rt.update(|_, tx| tx.focus(first.clone(), true));
    rt.frame(0.0);
    assert_eq!(focused(&rt).as_deref(), Some(first.as_str()));
    for _ in 0..STEPS {
        press(&mut rt, Key::Down);
    }
    settle(&mut rt);
    let far = row_key(STEPS);
    assert_eq!(focused(&rt).as_deref(), Some(far.as_str()));
    let row = find(&rt, &far);
    assert!(
        row.visible[3] > 0.0,
        "row {STEPS} is on screen: {:?}",
        row.visible
    );
    assert!(
        row.visible[1] + row.visible[3] <= REGULAR.1,
        "row {STEPS} is inside the window"
    );
}

#[test]
fn page_down_moves_the_focus_a_page_of_rows_and_keeps_it_in_view() {
    let app = App {
        brand: BRAND,
        page: page(),
        rename: TextEdit::default(),
        search: TextEdit::default(),
        sent: Vec::new(),
    };
    let mut rt = run(app, view, REGULAR, false);
    settle(&mut rt);
    let first = row_key(0);
    rt.update(|_, tx| tx.focus(first.clone(), true));
    rt.frame(0.0);
    for _ in 0..PAGES {
        press(&mut rt, Key::PageDown);
    }
    settle(&mut rt);
    let far = row_key(PAGES * PAGE_ROWS);
    assert_eq!(focused(&rt).as_deref(), Some(far.as_str()));
    let row = find(&rt, &far);
    assert!(row.visible[3] > 0.0, "{:?}", row.visible);
    assert!(row.visible[1] + row.visible[3] <= REGULAR.1);
}
