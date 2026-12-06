// What the host heard back: reads, refusals, and entering the section.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::drive::model::{DocKind, Listing, Reading};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveCapability, DriveIntent, DrivePage, DriveProblem, enter,
};

use super::{Fake, at, doc, read_of};

#[test]
fn a_failed_first_read_is_the_page_and_a_retry_reads_again() {
    let mut fake = Fake::default();
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Read,
        problem: DriveProblem::Unreachable,
    });
    assert!(fake.state.entries.is_none());
    assert_eq!(fake.state.failed, Some(DriveProblem::Unreachable));
    assert_eq!(fake.press(DriveIntent::Refresh), [read_of(None, "")]);
    assert!(fake.state.failed.is_none());
}

#[test]
fn a_failed_reread_keeps_the_rows_shown() {
    let mut fake = Fake::read();
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Read,
        problem: DriveProblem::Unreachable,
    });
    assert_eq!(fake.names().len(), 3);
    assert!(fake.state.failed.is_some());
}

#[test]
fn a_read_drops_picks_that_are_no_longer_there() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::Select(at("notes")));
    fake.press(DriveIntent::ToggleSelect(at("brief")));
    fake.hear(DriveAnswer::Listed {
        listing: Listing {
            entries: vec![doc("brief", "Brief.docx", DocKind::Word)],
            more: false,
        },
        extends: false,
    });
    assert_eq!(fake.state.selected, Some(vec![at("brief")]));
}

#[test]
fn entering_shows_the_list_and_reads_it() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::Open(at("notes")));
    fake.asked.clear();
    enter(&mut fake, Locale::Fr);
    assert_eq!(fake.state.page, DrivePage::List);
    assert_eq!(fake.state.locale, Locale::Fr);
    assert_eq!(fake.asked, [read_of(None, "")]);
}

#[test]
fn a_withheld_capability_is_named_in_the_reason() {
    let problem = DriveProblem::Withheld {
        capability: DriveCapability::Upload,
    };
    assert_eq!(
        problem.text(Locale::En),
        "Uploading a file is not available on this device yet."
    );
}

#[test]
fn a_kind_is_read_from_the_format_then_the_media_type() {
    assert_eq!(DocKind::of("markdown", "text/plain"), DocKind::Markdown);
    assert_eq!(DocKind::of("docx", ""), DocKind::Word);
    let sheet = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    assert_eq!(DocKind::of("", sheet), DocKind::Sheet);
    assert_eq!(DocKind::of("", "image/png").reading(), Reading::Unreadable);
    assert_eq!(DocKind::of("pptx", "").reading(), Reading::Page);
}
