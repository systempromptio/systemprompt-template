// The knowledge page on the page scaffold: its title and one line, the
// document's actions in the header, the tree, the document and the access
// panel as three columns at a desktop size (the tree at the list width,
// the access panel at its own), and one stacked column on a phone or in
// a pane, in every brand and scheme.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::page::{LIST_WIDTH, Place};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::{
    ACCESS_WIDTH, KNOWLEDGE_PAGE_KEY, KnowledgeColumns, knowledge_page,
};

use crate::views_support::{
    BRAND, COMPACT, REGULAR, assert_labelled, assert_still, find, has, matrix, run, tokens,
};

struct App {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    place: Place,
    access: bool,
}

fn part(key: &str) -> El {
    col().key(key.to_owned()).w_full().h_full()
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let columns = KnowledgeColumns {
        side: part("side"),
        document: part("document"),
        access: app.access.then(|| part("access")),
        actions: Vec::new(),
    };
    knowledge_page(t, columns, (app.place, app.size), Locale::En)
}

fn app(size: SizeClass, access: bool) -> App {
    App {
        brand: BRAND,
        dark: false,
        size,
        place: Place::Centre,
        access,
    }
}

#[test]
fn knowledge_the_page_has_a_title_and_three_columns_at_a_desktop_size() {
    for (brand, dark) in matrix() {
        let mut a = app(SizeClass::Regular, true);
        a.brand = brand;
        a.dark = dark;
        let rt = run(a, view, REGULAR, dark);
        assert_still(&rt);
        assert_labelled(&rt);
        for key in [
            KNOWLEDGE_PAGE_KEY,
            "knowledge-page-title",
            "knowledge-page-description",
            "knowledge-side-column",
            "knowledge-document-column",
            "knowledge-access-column",
        ] {
            assert!(has(&rt, key), "{key}");
        }
    }
    let rt = run(app(SizeClass::Regular, true), view, REGULAR, false);
    let side = find(&rt, "knowledge-side-column").rect;
    let doc = find(&rt, "knowledge-document-column").rect;
    let access = find(&rt, "knowledge-access-column").rect;
    assert!(
        (side[2] - LIST_WIDTH).abs() < 1.0,
        "the tree is {}",
        side[2]
    );
    assert!(
        (access[2] - ACCESS_WIDTH).abs() < 1.0,
        "access is {}",
        access[2]
    );
    assert!(side[0] < doc[0] && doc[0] < access[0]);
    assert!(doc[2] > side[2], "the document grows into the rest");
}

#[test]
fn knowledge_without_access_the_document_takes_the_rest() {
    let rt = run(app(SizeClass::Regular, false), view, REGULAR, false);
    assert!(!has(&rt, "knowledge-access-column"));
    assert!(has(&rt, "knowledge-document-column"));
}

#[test]
fn knowledge_on_a_phone_or_in_a_pane_the_columns_stack() {
    let rt = run(app(SizeClass::Compact, true), view, COMPACT, false);
    assert!(has(&rt, "knowledge-columns") && !has(&rt, "knowledge-side-column"));
    assert!(has(&rt, "side") && has(&rt, "document") && has(&rt, "access"));
    let mut a = app(SizeClass::Regular, false);
    a.place = Place::Pane;
    let rt = run(a, view, REGULAR, false);
    assert!(!has(&rt, "knowledge-side-column"));
    assert_eq!(find(&rt, KNOWLEDGE_PAGE_KEY).role, "region");
}
