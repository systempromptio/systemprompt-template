// The browser as the Drive's one list: the scopes as a compact segmented
// control, folders that open and the path back, the search and the sync in
// it, a row that prints no words meant for a screen reader, its owner and
// access as separate things, the verbs a row's access allows, and what a
// change tells.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit, col};
use systemprompt_ui_views::drive::browser::{
    Access, BrowserHost, BrowserInput, BrowserIntent, BrowserItem, BrowserNotice, BrowserPage,
    BrowserScope, DocType, NoticeVerb, Owner, Thumb, drive_browser, item_key,
};
use systemprompt_ui_views::drive::{Crumb, DriveRead, FOLDER_KEY, SYNC_KEY, SyncIssue};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::fixture::when;
use crate::views_support::{
    BRAND, COMPACT, REGULAR, assert_state, assert_still, find, has, matrix, read, run, sizes,
    tokens,
};

struct App {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    page: BrowserPage,
    rename: TextEdit,
    search: TextEdit,
    sent: Vec<BrowserIntent>,
}

const HOST: BrowserHost<App> = BrowserHost {
    send: |app, intent| app.sent.push(intent),
    filters: |app| &mut app.page.filters,
    rename: |app, _| &mut app.rename,
    search: |app| &mut app.search,
};

fn row(id: &str, name: &str, kind: DocType) -> BrowserItem {
    BrowserItem {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        kind,
        owner: Owner::Me,
        access: None,
        modified: when(3_600_000),
        trashed: false,
        can_edit: true,
        can_trash: kind != DocType::Folder,
        thumb: Thumb::None,
        editors: Vec::new(),
    }
}

fn page() -> BrowserPage {
    let mut page = BrowserPage::new(DriveRead::Ready, REGULAR.0);
    let mut shared = row("plan", "Plan 2027", DocType::Sheet);
    shared.owner = Owner::Person("Ana".to_owned());
    shared.access = Some(Access::Edit);
    shared.can_trash = false;
    let mut unnamed = row("memo", "Memo", DocType::Document);
    unnamed.owner = Owner::Unknown;
    unnamed.access = Some(Access::View);
    unnamed.can_edit = false;
    unnamed.can_trash = false;
    page.items = vec![
        row("folder:contracts", "Contracts", DocType::Folder),
        row("msa", "Master agreement", DocType::Document),
        shared,
        unnamed,
    ];
    page
}

fn app(size: SizeClass, page: BrowserPage) -> App {
    App {
        brand: BRAND,
        dark: false,
        size,
        page,
        rename: TextEdit::default(),
        search: TextEdit::default(),
        sent: Vec::new(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let input = BrowserInput {
        rename: &app.rename,
        search: &app.search,
        thumb: &|_| None,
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

fn click(rt: &mut Runtime<App>, key: &str) {
    let rect = find(rt, key).rect;
    let (x, y) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
}

fn sent(rt: &mut Runtime<App>) -> Vec<BrowserIntent> {
    read(rt, |app| app.sent.clone())
}

fn words(rt: &Runtime<App>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.text).collect()
}

#[test]
fn the_scopes_are_a_compact_control_not_full_width_tabs() {
    let rt = run(app(SizeClass::Regular, page()), view, REGULAR, false);
    let scopes = find(&rt, "browser-scopes");
    assert_ne!(scopes.role, "tablist", "a segmented control, not tabs");
    assert!(
        scopes.rect[2] < REGULAR.0 / 2.0,
        "the control is as wide as its options, not the pane: {:?}",
        scopes.rect
    );
    let rt = run(app(SizeClass::Compact, page()), view, COMPACT, false);
    assert_eq!(find(&rt, "browser-scopes").role, "group");
}

#[test]
fn a_row_prints_no_words_meant_for_a_screen_reader() {
    let rt = run(app(SizeClass::Regular, page()), view, REGULAR, false);
    let drawn = words(&rt);
    assert!(
        !drawn.iter().any(|w| w.starts_with("Select ")),
        "no \"Select name\" line: {drawn:?}"
    );
    assert!(
        !drawn
            .iter()
            .any(|w| w.starts_with("Owner:") || w.starts_with("Updated ")),
        "the owner and time lines are labels, not text: {drawn:?}"
    );
    let boxed = find(&rt, "browser-items-select-msa");
    assert!(
        boxed
            .label
            .as_deref()
            .is_some_and(|l| l.contains("Master agreement")),
        "{:?}",
        boxed.label
    );
}

#[test]
fn the_owner_is_a_name_and_the_access_a_quiet_label_of_its_own() {
    let rt = run(app(SizeClass::Regular, page()), view, REGULAR, false);
    let drawn = words(&rt);
    assert!(drawn.iter().any(|w| w == "Ana"), "{drawn:?}");
    let owner = find(&rt, "browser-items-cell-plan-1");
    assert_eq!(owner.label.as_deref(), Some("Owner: Ana"));
    assert!(
        !drawn
            .iter()
            .any(|w| w.contains("Owner: edit") || w.contains("Owner: view")),
        "an access level is never an owner: {drawn:?}"
    );
    assert!(has(&rt, &format!("{}-access", item_key("plan"))));
    assert!(drawn.iter().any(|w| w == "Can edit"));
    assert!(
        !has(&rt, &format!("{}-access", item_key("msa"))),
        "an owner needs none"
    );
    assert!(
        !has(&rt, &format!("{}-owner", item_key("memo"))),
        "an owner not read yet is left out"
    );
    assert!(has(&rt, &format!("{}-updated", item_key("memo"))));
}

#[test]
fn a_folder_row_opens_on_a_press_and_offers_open_rename_and_move() {
    let mut rt = run(app(SizeClass::Regular, page()), view, REGULAR, false);
    let row = "browser-items-row-folder:contracts";
    click(&mut rt, row);
    click(&mut rt, row);
    assert!(
        sent(&mut rt).contains(&BrowserIntent::Open(RowRef("folder:contracts".to_owned()))),
        "a double press opens the folder"
    );
    let mut folder = app(SizeClass::Regular, page());
    folder.page.menu = Some(RowRef("folder:contracts".to_owned()));
    let rt = run(folder, view, REGULAR, false);
    let base = item_key("folder:contracts");
    for key in ["open", "rename", "move"] {
        assert!(has(&rt, &format!("{base}-menu-{key}")), "{key}");
    }
    for key in ["copy", "link", "share", "trash", "transfer"] {
        assert!(!has(&rt, &format!("{base}-menu-{key}")), "{key}");
    }
}

#[test]
fn inside_a_folder_the_path_and_the_way_up_lead_back() {
    let mut inside = page();
    inside.scope = BrowserScope::Folder {
        id: RowRef("folder:acme".to_owned()),
        name: "Acme".to_owned(),
    };
    inside.path = vec![
        Crumb {
            id: RowRef("folder:clients".to_owned()),
            name: "Clients".to_owned(),
        },
        Crumb {
            id: RowRef("folder:acme".to_owned()),
            name: "Acme".to_owned(),
        },
    ];
    let mut rt = run(app(SizeClass::Regular, inside), view, REGULAR, false);
    assert!(has(&rt, "crumb-folder:clients") && has(&rt, "crumb-folder:acme"));
    click(&mut rt, "crumb-folder:clients");
    click(&mut rt, "crumb-root");
    click(&mut rt, "browser-up");
    assert_eq!(
        sent(&mut rt),
        [
            BrowserIntent::Open(RowRef("folder:clients".to_owned())),
            BrowserIntent::ShowMine,
            BrowserIntent::Up
        ]
    );
}

#[test]
fn the_search_is_in_the_browser_and_clears() {
    let mut searched = app(SizeClass::Regular, page());
    searched.search = TextEdit::new("plan".to_owned());
    let mut rt = run(searched, view, REGULAR, false);
    assert!(has(&rt, "browser-search"));
    click(&mut rt, "browser-search-clear");
    assert_eq!(sent(&mut rt), [BrowserIntent::ClearSearch]);
    let rt = run(app(SizeClass::Regular, page()), view, REGULAR, false);
    assert!(!has(&rt, "browser-search-clear"), "nothing to clear");
}

#[test]
fn the_sync_line_and_its_folder_are_the_browsers() {
    let mut synced = page();
    synced.sync.progress.failures = vec![SyncIssue {
        id: RowRef("sync".to_owned()),
        name: "Drive".to_owned(),
        cause: "The folder is full".to_owned(),
    }];
    let mut rt = run(app(SizeClass::Regular, synced), view, REGULAR, false);
    assert!(has(&rt, SYNC_KEY) && has(&rt, FOLDER_KEY));
    click(&mut rt, "sync-folder-choose");
    click(&mut rt, "sync-failures-sync-act");
    assert_eq!(
        sent(&mut rt),
        [BrowserIntent::ChooseSyncFolder, BrowserIntent::RetrySync]
    );
}

#[test]
fn a_bulk_action_is_offered_only_when_every_row_allows_it() {
    let mut chosen = app(SizeClass::Regular, page());
    chosen.page.selected = vec![RowRef("msa".to_owned()), RowRef("plan".to_owned())];
    let rt = run(chosen, view, REGULAR, false);
    assert!(has(&rt, "browser-bulk-move"), "both may be moved");
    assert!(
        !has(&rt, "browser-bulk-trash"),
        "one is not this person's to trash"
    );
    let mut readable = app(SizeClass::Regular, page());
    readable.page.selected = vec![RowRef("memo".to_owned())];
    let rt = run(readable, view, REGULAR, false);
    assert!(!has(&rt, "browser-bulk-move") && !has(&rt, "browser-bulk-trash"));
}

#[test]
fn a_change_is_told_with_its_way_back_or_its_cause() {
    let mut trashed = app(SizeClass::Regular, page());
    trashed.page.notice = Some(BrowserNotice::Trashed {
        items: vec![RowRef("msa".to_owned())],
        name: "Master agreement".to_owned(),
        skipped: 0,
    });
    let mut rt = run(trashed, view, REGULAR, false);
    let told = find(&rt, "browser-notice").label.unwrap_or_default();
    assert!(told.contains("Master agreement"), "{told}");
    click(&mut rt, "browser-notice-dismiss");
    assert_eq!(sent(&mut rt), [BrowserIntent::DismissNotice]);
    let mut refused = app(SizeClass::Regular, page());
    refused.page.notice = Some(BrowserNotice::Failed {
        verb: NoticeVerb::Rename,
        cause: "You do not have access to this.".to_owned(),
    });
    let rt = run(refused, view, REGULAR, false);
    let told = find(&rt, "browser-notice").label.unwrap_or_default();
    assert!(told.contains("rename") && told.contains("access"), "{told}");
}

#[test]
fn the_whole_browser_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let mut full = page();
            full.width = window.0;
            full.scope = BrowserScope::Folder {
                id: RowRef("folder:acme".to_owned()),
                name: "Acme".to_owned(),
            };
            full.path = vec![Crumb {
                id: RowRef("folder:acme".to_owned()),
                name: "Acme".to_owned(),
            }];
            full.more = true;
            full.notice = Some(BrowserNotice::Trashed {
                items: vec![RowRef("msa".to_owned()), RowRef("plan".to_owned())],
                name: "Master agreement".to_owned(),
                skipped: 0,
            });
            let mut host = app(size, full);
            host.brand = brand;
            host.dark = dark;
            let rt = run(host, view, window, dark);
            assert_still(&rt);
            assert_state(&rt, size);
            assert!(has(&rt, "browser-more") && has(&rt, SYNC_KEY), "{size:?}");
        }
    }
}
