// The Drive browser's head and rows as a pointer meets them: the head keeps
// its height when the first row is picked, so no row moves under the
// pointer; the name is a link that opens its row while a press elsewhere
// picks it; a row being renamed draws its field in the name's place; the
// menu column has no title to cut and the search shares the toolbar's line.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{
    BrowserFilters, BrowserHost, BrowserInput, BrowserIntent, BrowserItem, BrowserPage, DocType,
    Editing, Owner, Thumb, drive_browser, item_key,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::fixture::when;
use crate::views_support::{BRAND, REGULAR, find, has, read, run, tokens};

struct App {
    brand: Embedded,
    page: BrowserPage,
    rename: TextEdit,
    search: TextEdit,
    intents: Vec<BrowserIntent>,
}

fn item(id: &str, name: &str, kind: DocType) -> BrowserItem {
    BrowserItem {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        kind,
        owner: Owner::Me,
        access: None,
        modified: when(3_600_000),
        trashed: false,
        can_edit: true,
        can_trash: true,
        thumb: Thumb::None,
        editors: Vec::new(),
    }
}

fn send(app: &mut App, intent: BrowserIntent) {
    app.intents.push(intent);
}

fn filters(app: &mut App) -> &mut BrowserFilters {
    &mut app.page.filters
}

const HOST: BrowserHost<App> = BrowserHost {
    send,
    filters,
    rename: |a| &mut a.rename,
    search: |a| &mut a.search,
};

fn app() -> App {
    let mut page = BrowserPage::new(DriveRead::Ready, REGULAR.0);
    page.items = vec![
        item("contracts", "Contracts", DocType::Folder),
        item("msa", "Master agreement.docx", DocType::Document),
        item("plan", "Plan.xlsx", DocType::Sheet),
    ];
    App {
        brand: BRAND,
        page,
        rename: TextEdit::new("Master agreement.docx"),
        search: TextEdit::default(),
        intents: Vec::new(),
    }
}

fn thumb(_: &RowRef) -> Option<El> {
    None
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, false);
    let input = BrowserInput {
        rename: &app.rename,
        search: &app.search,
        thumb: &thumb,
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

fn press(rt: &mut systemprompt_ui_views::components::theme::rune::Runtime<App>, key: &str) {
    let rect = find(rt, key).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
}

#[test]
fn the_rows_stay_where_they_are_when_the_first_is_picked() {
    let rt = run(app(), view, REGULAR, false);
    let before = find(&rt, "browser-items-row-plan").rect;
    let head = find(&rt, "browser-head").rect;
    let mut picked = app();
    picked.page.selected = vec![RowRef("msa".to_owned())];
    let rt = run(picked, view, REGULAR, false);
    assert!(has(&rt, "browser-bulk"));
    let after = find(&rt, "browser-items-row-plan").rect;
    assert!((before[1] - after[1]).abs() < 0.5, "{before:?} {after:?}");
    assert!((head[3] - find(&rt, "browser-head").rect[3]).abs() < 0.5);
}

#[test]
fn the_name_opens_its_row_and_a_press_elsewhere_picks_it() {
    let mut rt = run(app(), view, REGULAR, false);
    press(&mut rt, &format!("{}-name", item_key("msa")));
    let sent = read(&mut rt, |a| a.intents.clone());
    assert_eq!(sent, [BrowserIntent::Open(RowRef("msa".to_owned()))]);
    press(&mut rt, &format!("{}-updated", item_key("plan")));
    let sent = read(&mut rt, |a| a.intents.clone());
    assert_eq!(
        sent,
        [
            BrowserIntent::Open(RowRef("msa".to_owned())),
            BrowserIntent::ToggleSelect(RowRef("plan".to_owned())),
        ]
    );
}

#[test]
fn a_row_being_renamed_draws_its_field_in_the_name_cell() {
    let mut renaming = app();
    renaming.page.editing = Editing::Rename(RowRef("msa".to_owned()));
    let rt = run(renaming, view, REGULAR, false);
    let field = find(&rt, &format!("{}-rename", item_key("msa"))).rect;
    let row = find(&rt, "browser-items-row-msa").rect;
    assert!(field[1] >= row[1] - 0.5 && field[1] + field[3] <= row[1] + row[3] + 0.5);
    assert!(!has(&rt, &format!("{}-name", item_key("msa"))));
    assert!(has(&rt, "browser-rename-save") && has(&rt, "browser-rename-cancel"));
}

#[test]
fn the_search_shares_the_toolbar_line_and_the_menu_column_has_no_title() {
    let rt = run(app(), view, REGULAR, false);
    let search = find(&rt, "browser-search-line").rect;
    let sort = find(&rt, "browser-sort").rect;
    let mid = |r: [f32; 4]| r[1] + r[3] / 2.0;
    assert!((mid(search) - mid(sort)).abs() < 1.0, "{search:?} {sort:?}");
    assert!(search[0] < sort[0]);
    let menu = find(&rt, "browser-items-head-3");
    assert!(menu.label.unwrap_or_default().is_empty());
}
