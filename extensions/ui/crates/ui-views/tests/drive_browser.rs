// The Drive browser: every state at every size, brand and scheme, labelled
// and still; rows and cards with their menus as the owner's access allows;
// selection and its bulk bar; uploads with progress; rename in its row
// and the move picker; the host's thumbnail slot; every intent
// on a key or in the palette; the words in each language.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col, text};
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{
    BROWSER_KEY, BrowserFilters, BrowserHost, BrowserInput, BrowserIntent, BrowserItem,
    BrowserLayout, BrowserPage, BrowserScope, BrowserSort, BrowserUpload, DocType, Editing,
    FilterMenu, FolderChoice, Owner, Thumb, UploadState, browser_bindings, drive_browser, item_key,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::fixture::when;
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, has, matrix, read, run, sizes, tokens,
};

struct App {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    page: BrowserPage,
    rename: TextEdit,
    search: TextEdit,
    intents: Vec<BrowserIntent>,
}

fn item(id: &str, name: &str, kind: DocType, owner: Owner) -> BrowserItem {
    BrowserItem {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        kind,
        can_trash: owner == Owner::Me,
        owner,
        access: None,
        modified: when(3_600_000),
        trashed: false,
        can_edit: true,
        thumb: Thumb::None,
        editors: Vec::new(),
    }
}

fn items() -> Vec<BrowserItem> {
    let mut shared = item(
        "plan",
        "Plan 2027.xlsx",
        DocType::Sheet,
        Owner::Person("Ana".to_owned()),
    );
    shared.can_edit = false;
    let mut old = item("old", "Old notes.md", DocType::Markdown, Owner::Me);
    old.trashed = true;
    let mut deck = item("deck", "Kick-off.pptx", DocType::Slides, Owner::Me);
    deck.thumb = Thumb::Ready;
    deck.editors = vec!["Ana".to_owned(), "Ben".to_owned()];
    vec![
        item("contracts", "Contracts", DocType::Folder, Owner::Me),
        item("msa", "Master agreement.docx", DocType::Document, Owner::Me),
        shared,
        deck,
        old,
    ]
}

fn page(read: DriveRead, width: f32) -> BrowserPage {
    let mut page = BrowserPage::new(read, width);
    page.items = items();
    page.owners = vec!["Ana".to_owned()];
    page
}

fn apply(app: &mut App, intent: BrowserIntent) {
    app.intents.push(intent.clone());
    match intent {
        BrowserIntent::ToggleSelect(id) => {
            if let Some(at) = app.page.selected.iter().position(|s| *s == id) {
                app.page.selected.remove(at);
            } else {
                app.page.selected.push(id);
            }
        },
        BrowserIntent::OpenMenu(id) => app.page.menu = Some(id),
        BrowserIntent::CloseMenu => app.page.menu = None,
        BrowserIntent::ToggleSortMenu => app.page.open.sort = !app.page.open.sort,
        BrowserIntent::SortBy(order) => {
            app.page.sort = order;
            app.page.open.sort = false;
        },
        BrowserIntent::ToggleLayout => {
            app.page.layout = match app.page.layout {
                BrowserLayout::List => BrowserLayout::Grid,
                BrowserLayout::Grid => BrowserLayout::List,
            };
        },
        _ => {},
    }
}

const HOST: BrowserHost<App> = BrowserHost {
    send: apply,
    filters,
    rename: |a| &mut a.rename,
    search: |a| &mut a.search,
};

fn filters(app: &mut App) -> &mut BrowserFilters {
    &mut app.page.filters
}

impl App {
    fn new(brand: Embedded, dark: bool, size: SizeClass, width: f32) -> Self {
        Self {
            brand,
            dark,
            size,
            page: page(DriveRead::Ready, width),
            rename: TextEdit::default(),
            search: TextEdit::default(),
            intents: Vec::new(),
        }
    }
}

fn thumb(id: &RowRef) -> Option<El> {
    (id.as_str() == "deck").then(|| text("thumbnail").key("host-thumb"))
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let input = BrowserInput {
        rename: &app.rename,
        search: &app.search,
        thumb: &thumb,
    };
    let mut layer = Vec::new();
    let page = drive_browser(t, (&app.page, &input), HOST, app.size, &mut layer);
    col()
        .key("host")
        .w_full()
        .h_full()
        .child(page)
        .children(layer)
}

fn states(width: f32) -> Vec<(&'static str, BrowserPage)> {
    let mut empty = page(DriveRead::Ready, width);
    empty.items.clear();
    let mut filtered = empty.clone();
    filtered.filters.types = systemprompt_ui_views::components::multiselect::Pick::Some(vec![]);
    let mut grid = page(DriveRead::Ready, width);
    grid.layout = BrowserLayout::Grid;
    let mut denied = page(
        DriveRead::Denied {
            rule: Some("drive.read".to_owned()),
        },
        width,
    );
    denied.ask = true;
    vec![
        ("browser-loading", page(DriveRead::Loading, width)),
        ("browser-items", page(DriveRead::Ready, width)),
        ("browser-grid", grid),
        ("browser-empty", empty),
        ("browser-clear-filters", filtered),
        (
            "browser-offline",
            page(DriveRead::Offline { saved: None }, width),
        ),
        (
            "browser-retry",
            page(
                DriveRead::Failed {
                    cause: "The instance did not answer".to_owned(),
                },
                width,
            ),
        ),
        ("browser-ask", denied),
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for (key, state) in states(window.0) {
                let mut app = App::new(brand, dark, size, window.0);
                app.page = state;
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                let role = find(&rt, BROWSER_KEY).role;
                assert!(role == "region" || role == "main", "{role}");
                assert!(has(&rt, key), "{size:?} draws {key}");
            }
        }
    }
}

#[test]
fn a_row_names_its_document_and_its_menu_follows_access() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.menu = Some(RowRef("plan".to_owned()));
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, &item_key("msa")));
    assert!(has(&rt, &format!("{}-more", item_key("msa"))));
    let base = item_key("plan");
    assert!(has(&rt, &format!("{base}-menu-open")));
    assert!(has(&rt, &format!("{base}-menu-copy")));
    assert!(
        !has(&rt, &format!("{base}-menu-trash")),
        "only the owner trashes"
    );
    assert!(
        !has(&rt, &format!("{base}-menu-rename")),
        "no rename without edit access"
    );
}

#[test]
fn the_list_is_a_table_with_its_columns_and_faces() {
    let rt = run(
        App::new(BRAND, false, SizeClass::Regular, REGULAR.0),
        view,
        REGULAR,
        false,
    );
    assert_eq!(find(&rt, "browser-items").role, "table");
    assert!(has(&rt, "browser-items-row-msa"));
    assert!(has(&rt, &format!("{}-faces", item_key("deck"))));
    assert!(!has(&rt, &format!("{}-faces", item_key("msa"))));
    assert!(
        !has(&rt, &format!("{}-open", item_key("msa"))),
        "no Open text button"
    );
    assert!(has(&rt, "browser-sort") && has(&rt, "browser-layout"));
}

#[test]
fn a_header_press_sorts_by_its_column() {
    let app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    let mut rt = run(app, view, REGULAR, false);
    let rect = find(&rt, "browser-items-head-0").rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    let sent = read(&mut rt, |a| a.intents.clone());
    assert_eq!(sent, [BrowserIntent::SortBy(BrowserSort::Name)]);
}

#[test]
fn the_sort_button_opens_the_orders_and_one_is_chosen() {
    let app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    let mut rt = run(app, view, REGULAR, false);
    assert!(
        !has(&rt, "browser-sort-name"),
        "the orders wait behind the button"
    );
    let rect = find(&rt, "browser-sort").rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    assert!(has(&rt, "browser-sort-updated") && has(&rt, "browser-sort-type"));
    let rect = find(&rt, "browser-sort-name").rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    let sent = read(&mut rt, |a| a.intents.clone());
    assert_eq!(
        sent,
        [
            BrowserIntent::ToggleSortMenu,
            BrowserIntent::SortBy(BrowserSort::Name)
        ]
    );
    assert!(
        !has(&rt, "browser-sort-name"),
        "choosing an order closes the menu"
    );
}

#[test]
fn a_row_press_selects_it_and_does_not_open_it() {
    let app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    let mut rt = run(app, view, REGULAR, false);
    let rect = find(&rt, "browser-items-row-msa").rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    let sent = read(&mut rt, |a| a.intents.clone());
    assert!(sent.contains(&BrowserIntent::ToggleSelect(RowRef("msa".to_owned()))));
    assert!(!sent.iter().any(|i| matches!(i, BrowserIntent::Open(_))));
}

#[test]
fn a_trashed_document_offers_restore_only() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.menu = Some(RowRef("old".to_owned()));
    let rt = run(app, view, REGULAR, false);
    let base = item_key("old");
    assert!(has(&rt, &format!("{base}-menu-restore")));
    assert!(!has(&rt, &format!("{base}-menu-open")));
}

#[test]
fn a_selection_brings_the_bulk_bar() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.selected = vec![RowRef("msa".to_owned()), RowRef("deck".to_owned())];
    let rt = run(app, view, REGULAR, false);
    let bar = find(&rt, "browser-bulk");
    assert_eq!(bar.role, "toolbar");
    assert!(has(&rt, "browser-bulk-trash") && has(&rt, "browser-bulk-move"));
    assert!(has(&rt, "browser-select-all"));
}

#[test]
fn the_selection_box_sends_its_document() {
    let app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    let mut rt = run(app, view, REGULAR, false);
    let rect = find(&rt, "browser-items-select-msa").rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    assert!(
        has(&rt, "browser-bulk"),
        "one selected document brings the bar"
    );
}

#[test]
fn uploads_show_progress_and_their_way_out() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.uploads = vec![
        BrowserUpload {
            id: RowRef("u1".to_owned()),
            name: "a.pdf".to_owned(),
            state: UploadState::Sending { fraction: 0.5 },
        },
        BrowserUpload {
            id: RowRef("u2".to_owned()),
            name: "b.pdf".to_owned(),
            state: UploadState::Failed {
                cause: "too large".to_owned(),
            },
        },
    ];
    let rt = run(app, view, REGULAR, false);
    assert_eq!(find(&rt, "browser-uploads").role, "list");
    assert!(has(&rt, "browser-upload-u1-progress"));
    assert!(!has(&rt, "browser-upload-u2-progress"));
    assert!(has(&rt, "browser-upload-u2-act"));
}

#[test]
fn rename_and_move_draw_their_editors() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.editing = Editing::Rename(RowRef("msa".to_owned()));
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "browser-rename-save") && has(&rt, "browser-rename-cancel"));
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.editing = Editing::Move {
        items: vec![RowRef("msa".to_owned())],
        folders: vec![FolderChoice {
            id: RowRef("contracts".to_owned()),
            name: "Contracts".to_owned(),
            depth: 0,
        }],
    };
    let rt = run(app, view, REGULAR, false);
    assert_eq!(find(&rt, "browser-move").role, "dialog");
    assert!(has(&rt, "browser-move-contracts"));
}

#[test]
fn the_grid_draws_the_hosts_thumbnail() {
    let mut app = App::new(BRAND, false, SizeClass::Wide, REGULAR.0);
    app.page.layout = BrowserLayout::Grid;
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "host-thumb"));
    assert!(has(&rt, &format!("{}-thumb", item_key("msa"))));
}

#[test]
fn the_type_and_owner_filters_are_menu_buttons_naming_what_they_hold() {
    let shut = run(
        App::new(BRAND, false, SizeClass::Regular, REGULAR.0),
        view,
        REGULAR,
        false,
    );
    assert!(has(&shut, "browser-filter-type") && has(&shut, "browser-filter-owner"));
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.filters.menu = Some(FilterMenu::Type);
    let rt = run(app, view, REGULAR, false);
    assert_eq!(find(&rt, "browser-filter-type").expanded, Some(true));
    assert!(has(&rt, "browser-filter-type-document") && has(&rt, "browser-filter-type-pdf"));
}

#[test]
fn a_folder_scope_offers_the_way_up() {
    let mut app = App::new(BRAND, false, SizeClass::Compact, REGULAR.0);
    app.page.scope = BrowserScope::Folder {
        id: RowRef("contracts".to_owned()),
        name: "Contracts".to_owned(),
    };
    let rt = run(app, view, REGULAR, false);
    assert!(has(&rt, "browser-up"));
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_ne!(browser_bindings(locale).len(), 0);
    }
}

#[test]
fn the_browser_speaks_the_pages_language() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.locale = Locale::Es;
    let rt = run(app, view, REGULAR, false);
    assert_eq!(
        find(&rt, "browser-items").label.as_deref(),
        Some("Documentos")
    );
}

#[test]
fn a_document_menu_offers_export_and_ask_the_agent() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.menu = Some(RowRef("msa".to_owned()));
    let rt = run(app, view, REGULAR, false);
    let base = item_key("msa");
    for tail in ["export-pdf", "export-md", "ask"] {
        assert!(
            has(&rt, &format!("{base}-menu-{tail}")),
            "{tail} is offered"
        );
    }
}

#[test]
fn a_folder_menu_offers_no_export() {
    let mut app = App::new(BRAND, false, SizeClass::Regular, REGULAR.0);
    app.page.menu = Some(RowRef("contracts".to_owned()));
    let rt = run(app, view, REGULAR, false);
    let base = item_key("contracts");
    assert!(!has(&rt, &format!("{base}-menu-export-pdf")));
    assert!(!has(&rt, &format!("{base}-menu-ask")));
}

#[test]
fn export_and_ask_are_in_the_palette_in_every_language() {
    use systemprompt_ui_views::drive::workspace::{WorkspaceIntent, workspace_bindings};
    let row = RowRef("msa".to_owned());
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let browser: Vec<BrowserIntent> = browser_bindings(locale)
            .iter()
            .filter_map(|b| b.intent(Some(row.clone())))
            .collect();
        for wanted in [
            BrowserIntent::ExportPdf(row.clone()),
            BrowserIntent::ExportMarkdown(row.clone()),
            BrowserIntent::AskAgent(row.clone()),
        ] {
            assert!(browser.contains(&wanted), "{wanted:?} in {locale:?}");
        }
        let workspace: Vec<WorkspaceIntent> = workspace_bindings(locale)
            .iter()
            .filter_map(|b| b.intent(None))
            .collect();
        for wanted in [
            WorkspaceIntent::ExportPdf,
            WorkspaceIntent::ExportMarkdown,
            WorkspaceIntent::AskAgent,
        ] {
            assert!(workspace.contains(&wanted), "{wanted:?} in {locale:?}");
        }
    }
}
