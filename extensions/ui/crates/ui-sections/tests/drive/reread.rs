// A folder read again: the rows drawn stay until the answer lands, and only
// the first read of a place draws nothing while it waits; rows paged in
// after the first page stay drawn through a refresh.

use systemprompt_ui_sections::drive::model::{DocKind, Listing};
use systemprompt_ui_sections::drive::{DriveAnswer, DriveIntent, DrivePage, DriveProblem, enter};

use super::{Fake, at, doc, read_of};

#[test]
fn a_refresh_keeps_the_rows_drawn_until_its_answer_lands() {
    let mut fake = Fake::read();
    let asked = fake.press(DriveIntent::Refresh);
    assert_eq!(asked.len(), 1);
    assert_eq!(fake.names(), ["Plans", "Brief.docx", "Notes.md"]);
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![doc("notes", "Notes.md", DocKind::Markdown)],
            more: false,
        },
        extends: false,
    });
    assert_eq!(fake.names(), ["Notes.md"]);
}

#[test]
fn a_return_from_a_document_keeps_the_rows_drawn() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::Open(at("notes")));
    assert!(matches!(fake.state.page, DrivePage::Document(_)));
    fake.press(DriveIntent::Back);
    assert_eq!(fake.state.page, DrivePage::List);
    let locale = fake.state.locale;
    enter(&mut fake, locale);
    assert_eq!(fake.names(), ["Plans", "Brief.docx", "Notes.md"]);
}

#[test]
fn only_the_first_read_of_a_place_draws_nothing_while_it_waits() {
    let mut fake = Fake::default();
    fake.press(DriveIntent::Refresh);
    assert!(fake.state.entries.is_none());
    let mut fake = Fake::read();
    fake.press(DriveIntent::Open(at("plans")));
    assert!(fake.state.entries.is_none());
}

#[test]
fn a_refresh_keeps_the_rows_paged_in_after_the_first_page() {
    let mut fake = Fake::default();
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![doc("notes", "Notes.md", DocKind::Markdown)],
            more: true,
        },
        extends: false,
    });
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![doc("zeta", "Zeta.md", DocKind::Markdown)],
            more: false,
        },
        extends: true,
    });
    assert_eq!(fake.names(), ["Notes.md", "Zeta.md"]);
    fake.press(DriveIntent::Refresh);
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![doc("notes", "Notes.md", DocKind::Markdown)],
            more: true,
        },
        extends: false,
    });
    assert_eq!(fake.names(), ["Notes.md", "Zeta.md"]);
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![doc("zeta", "Zeta.md", DocKind::Markdown)],
            more: false,
        },
        extends: true,
    });
    assert_eq!(fake.names(), ["Notes.md", "Zeta.md"]);
}

#[test]
fn a_refresh_reads_the_folder_shown_with_the_search_it_answers() {
    let mut fake = Fake::read();
    fake.state.search.text = "brief".to_owned();
    fake.press(DriveIntent::Search);
    fake.state.failed = Some(DriveProblem::Unreachable);
    let asked = fake.press(DriveIntent::Refresh);
    assert_eq!(asked, [read_of(None, "brief")]);
    assert!(fake.state.failed.is_none());
}
