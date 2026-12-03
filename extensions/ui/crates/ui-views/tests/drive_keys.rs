// The Drive by keyboard alone: the tree pattern (Right opens a folder,
// Left shuts it, Down moves on), Enter opens a document and lands on the
// preview's heading, Escape closes it and focus goes back to the row; and
// every intent has a key or a palette entry.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::drive::{
    DriveIntent, PREVIEW_HEADING_KEY, drive_bindings_in, entry_key,
};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::transcript::RowRef;

use crate::drive_host::{DriveApp, view};
use crate::views_support::{BRAND, REGULAR, focused, has, press, read, run, settle};

fn focus(rt: &mut systemprompt_ui_views::components::theme::rune::Runtime<DriveApp>, key: &str) {
    rt.update(|_, tx| tx.focus(key.to_owned(), true));
    rt.frame(0.0);
}

#[test]
fn right_opens_a_folder_and_left_shuts_it() {
    let mut rt = run(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let design = entry_key("design");
    focus(&mut rt, &design);
    press(&mut rt, Key::Right);
    assert!(read(&mut rt, |a| a.open.contains(&"design")));
    settle(&mut rt);
    assert!(
        has(&rt, &entry_key("brand")),
        "its children are in the tree"
    );
    press(&mut rt, Key::Left);
    assert!(read(&mut rt, |a| !a.open.contains(&"design")));
}

#[test]
fn down_moves_through_the_tree_and_enter_opens_a_document() {
    let mut rt = run(
        DriveApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    focus(&mut rt, &entry_key("archive"));
    press(&mut rt, Key::Down);
    assert_eq!(focused(&rt).as_deref(), Some(entry_key("msa").as_str()));
    press(&mut rt, Key::Enter);
    settle(&mut rt);
    assert!(read(&mut rt, |a| a
        .intents
        .contains(&DriveIntent::Open(RowRef("msa".to_owned())))));
    assert_eq!(
        focused(&rt).as_deref(),
        Some(PREVIEW_HEADING_KEY),
        "focus lands on the heading"
    );
    press(&mut rt, Key::Escape);
    settle(&mut rt);
    assert!(read(&mut rt, |a| a.page.preview.is_none()));
    assert_eq!(
        focused(&rt).as_deref(),
        Some(entry_key("msa").as_str()),
        "focus goes back to the row"
    );
}

#[test]
fn every_intent_has_a_key_or_a_palette_entry() {
    let table = drive_bindings_in(Locale::En);
    let sample = [
        DriveIntent::Open(RowRef("x".to_owned())),
        DriveIntent::ToggleFolder(RowRef("x".to_owned())),
        DriveIntent::OpenCrumb(RowRef("x".to_owned())),
        DriveIntent::ClosePreview,
        DriveIntent::CycleSort,
        DriveIntent::Search,
        DriveIntent::ClearSearch,
        DriveIntent::LoadMore,
        DriveIntent::RetryLoad,
        DriveIntent::RetrySync,
        DriveIntent::ToggleSyncIssues,
        DriveIntent::Resolve(RowRef("x".to_owned())),
        DriveIntent::OpenInBrowser(RowRef("x".to_owned())),
        DriveIntent::ReviewInBrowser(RowRef("x".to_owned())),
        DriveIntent::AcceptProposal(RowRef("x".to_owned())),
        DriveIntent::RejectProposal(RowRef("x".to_owned())),
        DriveIntent::AskForAccess,
    ];
    for want in sample {
        let reached = table
            .iter()
            .any(|b| b.intent(Some(RowRef("x".to_owned()))).as_ref() == Some(&want));
        assert!(reached, "{want:?} has no binding");
    }
}
