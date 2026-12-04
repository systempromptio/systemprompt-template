// The browser's rows by kind: a glyph of its own for each kind of file, and
// the column of who is editing now drawn only while someone is.

use systemprompt_ui_views::components::glyphs as sp;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::components::theme::rune_kit::glyphs as kit;
use systemprompt_ui_views::drive::DriveRead;
use systemprompt_ui_views::drive::browser::{
    BrowserHost, BrowserInput, BrowserItem, BrowserPage, DocType, Owner, Thumb, drive_browser,
    kind_glyph,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::fixture::when;
use crate::views_support::{BRAND, WIDE, has, run, settle, tokens};

struct App {
    page: BrowserPage,
    rename: TextEdit,
    search: TextEdit,
}

const HOST: BrowserHost<App> = BrowserHost {
    send: |_, _| {},
    filters: |app| &mut app.page.filters,
    rename: |app| &mut app.rename,
    search: |app| &mut app.search,
};

fn item(id: &str, kind: DocType, editors: &[&str]) -> BrowserItem {
    BrowserItem {
        id: RowRef(id.to_owned()),
        name: format!("{id} file"),
        kind,
        owner: Owner::Me,
        access: None,
        modified: when(3_600_000),
        trashed: false,
        can_edit: true,
        can_trash: true,
        thumb: Thumb::None,
        editors: editors.iter().map(|n| (*n).to_owned()).collect(),
    }
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(BRAND, false);
    let input = BrowserInput {
        rename: &app.rename,
        search: &app.search,
        thumb: &|_| None,
    };
    let mut layer = Vec::new();
    let page = drive_browser(t, (&app.page, &input), HOST, SizeClass::Wide, &mut layer);
    col()
        .key("host")
        .w_full()
        .h_full()
        .child(page)
        .children(layer)
}

fn header_drawn(editors: &[&str]) -> bool {
    let mut page = BrowserPage::new(DriveRead::Ready, WIDE.0);
    page.items = vec![
        item("plan", DocType::Sheet, editors),
        item("brief", DocType::Document, &[]),
    ];
    let app = App {
        page,
        rename: TextEdit::default(),
        search: TextEdit::default(),
    };
    let mut rt = run(app, view, WIDE, false);
    settle(&mut rt);
    has(&rt, "browser-items-head-2") && has(&rt, "browser-items-head-4")
}

#[test]
fn every_kind_of_file_draws_a_glyph_of_its_own() {
    assert_eq!(kind_glyph(DocType::Sheet).name, sp::SHEET.name);
    assert_eq!(kind_glyph(DocType::Slides).name, sp::DECK.name);
    assert_eq!(kind_glyph(DocType::Pdf).name, sp::PDF.name);
    assert_eq!(kind_glyph(DocType::Html).name, kit::FILE_CODE.name);
    assert_eq!(kind_glyph(DocType::Image).name, kit::FILE_IMAGE.name);
    assert_eq!(kind_glyph(DocType::Document).name, kit::FILE_TEXT.name);
    assert_eq!(kind_glyph(DocType::Folder).name, kit::FOLDER.name);
    assert_ne!(kind_glyph(DocType::Sheet).name, kit::FILE.name);
    let kinds = [
        DocType::Document,
        DocType::Sheet,
        DocType::Slides,
        DocType::Html,
        DocType::Pdf,
        DocType::Image,
        DocType::Folder,
    ];
    for (at, one) in kinds.iter().enumerate() {
        for other in &kinds[at + 1..] {
            assert_ne!(kind_glyph(*one).name, kind_glyph(*other).name);
        }
    }
}

#[test]
fn the_editing_column_shows_only_while_someone_edits() {
    assert!(!header_drawn(&[]));
    assert!(header_drawn(&["Ana"]));
}
