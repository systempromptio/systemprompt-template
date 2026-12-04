// The list laid out and narrowed: rows or tiles, the order by kind and by
// a column's direction, filters over kinds and owners, and select all.

use systemprompt_ui_sections::drive::model::{DocKind, Listing, SortKey};
use systemprompt_ui_sections::drive::{DriveAnswer, DriveIntent, Layout};

use super::{Fake, at, doc, folder};

fn mixed() -> Fake {
    let mut fake = Fake::default();
    let mut theirs = doc("deck", "Deck.pptx", DocKind::Slides);
    theirs.owner = "Grace".to_owned();
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![
                doc("notes", "Notes.md", DocKind::Markdown),
                folder("plans", "Plans"),
                doc("brief", "Brief.docx", DocKind::Word),
                theirs,
            ],
            more: false,
        },
        extends: false,
    });
    fake
}

#[test]
fn the_layout_is_set_and_asks_nothing() {
    let mut fake = mixed();
    assert_eq!(fake.state.layout, Layout::List);
    assert_eq!(fake.press(DriveIntent::SetLayout(Layout::Grid)), Vec::new());
    assert_eq!(fake.state.layout, Layout::Grid);
}

#[test]
fn the_kind_order_groups_documents_and_a_header_names_the_direction() {
    let mut fake = mixed();
    fake.press(DriveIntent::SortBy(SortKey::Kind));
    assert_eq!(
        fake.names(),
        ["Plans", "Notes.md", "Brief.docx", "Deck.pptx"]
    );
    fake.press(DriveIntent::SortDir(true));
    assert_eq!(
        fake.names(),
        ["Plans", "Deck.pptx", "Brief.docx", "Notes.md"]
    );
    fake.press(DriveIntent::SortDir(true));
    assert!(fake.state.order.descending);
    fake.press(DriveIntent::SortBy(SortKey::Kind));
    assert!(!fake.state.order.descending);
}

#[test]
fn filters_narrow_the_rows_and_select_all_takes_only_what_is_shown() {
    let mut fake = mixed();
    fake.press(DriveIntent::ToggleFilters);
    assert!(fake.state.filters_open);
    fake.press(DriveIntent::Select(at("plans")));
    fake.press(DriveIntent::SetKinds(vec![
        DocKind::Markdown,
        DocKind::Slides,
    ]));
    assert_eq!(fake.names(), ["Deck.pptx", "Notes.md"]);
    assert_eq!(fake.state.selected, Some(Vec::new()));
    fake.press(DriveIntent::SelectAll);
    assert_eq!(fake.state.selected, Some(vec![at("deck"), at("notes")]));
    fake.press(DriveIntent::SetOwners(vec!["Grace".to_owned()]));
    assert_eq!(fake.names(), ["Deck.pptx"]);
    assert_eq!(fake.state.selected, Some(vec![at("deck")]));
    fake.press(DriveIntent::ClearFilters);
    assert!(fake.state.filters.is_empty());
    assert_eq!(fake.names().len(), 4);
}
