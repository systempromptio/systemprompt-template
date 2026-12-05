// Moving through the Drive: scopes, folders and the path, search, order,
// the selection and back.

use systemprompt_ui_sections::drive::model::{DriveScope, Listing, SortKey};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveIntent, DrivePage, DriveRequest, DriveSheet,
};

use super::{Fake, at, folder, read_of};

#[test]
fn folders_stand_first_then_names_in_order() {
    let fake = Fake::read();
    assert_eq!(fake.names(), ["Plans", "Brief.docx", "Notes.md"]);
}

#[test]
fn the_same_sort_key_again_turns_the_order_round() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskSort);
    assert!(matches!(fake.state.sheet, DriveSheet::Sort));
    fake.press(DriveIntent::SortBy(SortKey::Name));
    assert_eq!(fake.names(), ["Plans", "Notes.md", "Brief.docx"]);
    assert!(!fake.state.sheet.is_open());
}

#[test]
fn another_scope_reads_it_from_the_top_with_nothing_left_drawn() {
    let mut fake = Fake::read();
    let asked = fake.press(DriveIntent::Show(DriveScope::Shared));
    assert_eq!(
        asked,
        [DriveRequest::Read {
            scope: DriveScope::Shared,
            folder: None,
            query: String::new(),
        }]
    );
    assert!(fake.state.entries.is_none());
    assert_eq!(
        fake.press(DriveIntent::Show(DriveScope::Shared)),
        Vec::new()
    );
}

#[test]
fn another_scope_leaves_the_search() {
    let mut fake = Fake::read();
    fake.state.search.text = "plan".to_owned();
    fake.press(DriveIntent::Search);
    let asked = fake.press(DriveIntent::Show(DriveScope::Shared));
    assert_eq!(
        asked,
        [DriveRequest::Read {
            scope: DriveScope::Shared,
            folder: None,
            query: String::new(),
        }]
    );
    assert_eq!(fake.state.search.text, "");
    assert!(!fake.state.is_searching());
}

#[test]
fn a_folder_opens_onto_the_path_and_up_leaves_it() {
    let mut fake = Fake::read();
    let asked = fake.press(DriveIntent::Open(at("plans")));
    assert_eq!(asked, [read_of(Some("plans"), "")]);
    assert_eq!(fake.state.trail.len(), 1);
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![folder("q3", "Q3")],
            more: false,
        },
        extends: false,
    });
    fake.press(DriveIntent::Open(at("q3")));
    assert_eq!(fake.state.trail.len(), 2);
    let asked = fake.press(DriveIntent::OpenCrumb(None));
    assert_eq!(asked, [read_of(None, "")]);
    assert_eq!(fake.state.trail, Vec::new());
    assert_eq!(fake.press(DriveIntent::Up), Vec::new());
}

#[test]
fn a_search_reads_the_query_once_and_clearing_reads_the_folder() {
    let mut fake = Fake::read();
    fake.state.search.text = "  plan ".to_owned();
    assert_eq!(fake.press(DriveIntent::Search), [read_of(None, "plan")]);
    assert_eq!(fake.press(DriveIntent::Search), Vec::new());
    assert_eq!(fake.press(DriveIntent::ClearSearch), [read_of(None, "")]);
    assert_eq!(fake.state.search.text, "");
}

#[test]
fn more_is_asked_once_while_a_page_follows() {
    let mut fake = Fake::read();
    assert_eq!(fake.press(DriveIntent::More), Vec::new());
    fake.state.more = true;
    assert_eq!(fake.press(DriveIntent::More), [DriveRequest::More]);
    assert_eq!(fake.press(DriveIntent::More), Vec::new());
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![folder("old", "Old")],
            more: false,
        },
        extends: true,
    });
    assert_eq!(fake.names().len(), 4);
    assert!(!fake.state.loading_more);
}

#[test]
fn while_picking_a_press_picks_instead_of_opening() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::ToggleMenu(at("notes")));
    fake.press(DriveIntent::Select(at("notes")));
    assert!(!fake.state.sheet.is_open());
    assert_eq!(fake.press(DriveIntent::Open(at("plans"))), Vec::new());
    assert!(fake.state.is_selected(&at("plans")));
    fake.press(DriveIntent::Open(at("plans")));
    assert!(!fake.state.is_selected(&at("plans")));
    fake.press(DriveIntent::SelectAll);
    assert_eq!(fake.state.selected.as_ref().map(Vec::len), Some(3));
    fake.press(DriveIntent::Back);
    assert!(!fake.state.is_selecting());
}

#[test]
fn back_closes_what_is_on_top_first() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::Open(at("notes")));
    fake.press(DriveIntent::ShowComments);
    fake.press(DriveIntent::Back);
    assert!(!fake.state.sheet.is_open());
    assert_eq!(fake.state.page, DrivePage::Document(at("notes")));
    fake.press(DriveIntent::Back);
    assert_eq!(fake.state.page, DrivePage::List);
    assert!(fake.state.reader.is_none());
}

#[test]
fn what_is_typed_narrows_the_rows_held_before_the_search_is_asked() {
    let mut fake = Fake::read();
    fake.state.search.text = "no".to_owned();
    assert!(fake.state.search_due());
    assert_eq!(fake.names(), ["Notes.md"]);
    fake.state.search.text = "BRIEF ".to_owned();
    assert_eq!(fake.names(), ["Brief.docx"]);
    fake.state.search.text = String::new();
    assert_eq!(fake.names(), ["Plans", "Brief.docx", "Notes.md"]);
}

#[test]
fn the_typed_search_once_asked_shows_what_the_host_found() {
    let mut fake = Fake::read();
    fake.state.search.text = "plan".to_owned();
    let asked = fake.press(DriveIntent::Search);
    assert_eq!(asked, [read_of(None, "plan")]);
    assert!(!fake.state.search_due());
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![folder("q3", "Q3 roadmap")],
            more: false,
        },
        extends: false,
    });
    assert_eq!(fake.names(), ["Q3 roadmap"]);
}
