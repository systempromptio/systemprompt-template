// The phone as the Drive's host, with no instance: where each of the
// section's requests goes, what a device without a picker, a clipboard or a
// web pane is told, how the route stack and Back follow the section, and
// that what the section opens is a sheet or a confirmation on the overlay.

use std::sync::Arc;

use systemprompt_ui_phone::live::drive::DriveCall;
use systemprompt_ui_phone::platform::Effect;
use systemprompt_ui_phone::state::drive::PickedFile;
use systemprompt_ui_phone::{Destination, Intent, MemoryPlatform, PhoneState, Screen};
use systemprompt_ui_sections::drive::model::{DocKind, DriveScope};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveBody, DriveCapability, DriveIntent, DrivePage, DriveProblem, DriveRequest,
    DriveSheet,
};
use systemprompt_ui_views::drive::section::{DRIVE_NOTICE_KEY, DRIVE_PAGE_FRAME_KEY, entry_key};

use crate::scenes::drive::{BRIEF, NOTES, PLANS, at, drive, hear, listing};
use crate::support::{COMPACT, find, has, now, run, settle, tap};

fn calls(state: &mut PhoneState) -> Vec<DriveCall> {
    let queued = std::mem::take(&mut state.outbox);
    std::mem::take(&mut state.sent)
        .into_iter()
        .chain(queued)
        .filter_map(|intent| match intent {
            Intent::Drive(call) => Some(*call),
            _ => None,
        })
        .collect()
}

fn asks(state: &mut PhoneState) -> Vec<DriveRequest> {
    calls(state)
        .into_iter()
        .filter_map(|call| match call {
            DriveCall::Ask(request) => Some(request),
            _ => None,
        })
        .collect()
}

// A signed-in phone on a device with a picker, a clipboard and a web pane.
fn equipped() -> (PhoneState, Arc<MemoryPlatform>) {
    systemprompt_ui_phone::entry::install_theme();
    let platform = Arc::new(MemoryPlatform::new(true));
    let mut state = PhoneState::offline(COMPACT, Arc::<MemoryPlatform>::clone(&platform)).at(now());
    state.admitted = systemprompt_ui_phone::model::Admitted::ALL;
    state.go(Destination::Documents);
    state.drive_intent(DriveIntent::Show(DriveScope::Mine));
    hear(
        &mut state,
        DriveAnswer::Listed {
            listing: listing(),
            extends: false,
        },
    );
    drop(calls(&mut state));
    (state, platform)
}

#[test]
fn entering_documents_reads_the_drive() {
    let (mut state, _) = crate::support::signed_in(COMPACT);
    state.go(Destination::Documents);
    let asked = asks(&mut state);
    assert!(
        matches!(asked.as_slice(), [DriveRequest::Read { folder: None, .. }]),
        "{asked:?}"
    );
}

#[test]
fn the_rows_draw_with_touch_targets_and_a_folder_opens_with_a_way_back() {
    let mut rt = run(drive(), COMPACT, false);
    settle(&mut rt);
    for key in [
        entry_key(PLANS),
        entry_key(NOTES),
        systemprompt_ui_phone::view::CREATE_KEY.to_owned(),
    ] {
        assert!(find(&rt, &key).rect[3] >= 44.0, "{key} is a touch target");
    }
    drop(calls(&mut rt.state));
    tap(&mut rt, &entry_key(PLANS));
    settle(&mut rt);
    let asked = asks(&mut rt.state);
    assert!(
        matches!(asked.as_slice(), [DriveRequest::Read { folder: Some(folder), .. }] if folder == &at(PLANS)),
        "{asked:?}"
    );
    assert!(has(&rt, "drive-up"));
    assert!(rt.state.back(), "back goes up a folder");
    assert_eq!(rt.state.drive.trail.len(), 0);
    assert!(!rt.state.back(), "at the top there is nowhere back");
}

#[test]
fn a_document_is_pushed_over_the_list_and_back_leaves_it() {
    let mut rt = run(drive(), COMPACT, false);
    settle(&mut rt);
    drop(calls(&mut rt.state));
    tap(&mut rt, &entry_key(NOTES));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Document(NOTES.to_owned()));
    let asked = asks(&mut rt.state);
    assert!(asked.contains(&DriveRequest::Open(at(NOTES))), "{asked:?}");
    assert!(
        asked.iter().any(|ask| matches!(
            ask,
            DriveRequest::Body {
                kind: DocKind::Markdown,
                ..
            }
        )),
        "{asked:?}"
    );
    hear(
        &mut rt.state,
        DriveAnswer::Body {
            id: at(NOTES),
            body: DriveBody::Markdown("# Notes\n\nHello".to_owned()),
        },
    );
    rt.invalidate();
    settle(&mut rt);
    assert!(has(&rt, "drive-document-markdown"));
    assert!(rt.state.back());
    assert_eq!(rt.state.routes.top(), &Screen::Documents);
    assert_eq!(rt.state.drive.page, DrivePage::List);
}

#[test]
fn a_row_menu_is_a_sheet_and_a_trash_is_confirmed_before_it_is_asked() {
    let mut rt = run(drive(), COMPACT, false);
    settle(&mut rt);
    drop(calls(&mut rt.state));
    tap(&mut rt, &format!("drive-menu-{NOTES}"));
    settle(&mut rt);
    assert!(has(&rt, "drive-menu-rename") && has(&rt, "drive-menu-trash"));
    tap(&mut rt, "drive-menu-trash");
    settle(&mut rt);
    assert!(matches!(rt.state.drive.sheet, DriveSheet::Trash(_)));
    assert!(
        asks(&mut rt.state).is_empty(),
        "nothing is trashed before the answer"
    );
    rt.state.drive_intent(DriveIntent::ConfirmTrash);
    let asked = asks(&mut rt.state);
    assert!(
        matches!(asked.as_slice(), [DriveRequest::Trash { .. }]),
        "{asked:?}"
    );
    assert!(!rt.state.drive.sheet.is_open());
}

#[test]
fn back_closes_what_is_open_before_it_leaves() {
    let mut state = drive();
    state.drive_intent(DriveIntent::AskCreate);
    assert!(state.back());
    assert!(!state.drive.sheet.is_open());
    assert_eq!(state.routes.top(), &Screen::Documents);
}

#[test]
fn an_upload_on_a_device_with_no_picker_is_refused_with_what_is_missing() {
    let mut state = drive();
    drop(calls(&mut state));
    state.drive_intent(DriveIntent::Upload);
    assert_eq!(calls(&mut state).len(), 0);
    let notice = state.drive.notice.expect("a refusal is said");
    assert_eq!(
        notice.problem,
        DriveProblem::Withheld {
            capability: DriveCapability::Upload
        }
    );
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, DRIVE_NOTICE_KEY));
}

#[test]
fn a_picked_file_is_uploaded_to_the_folder_shown_and_a_closed_picker_sends_nothing() {
    let (mut state, platform) = equipped();
    state.drive_intent(DriveIntent::Upload);
    assert!(platform.effects().contains(&Effect::FilePickRequested));
    state.file_picked(Some(PickedFile {
        name: "notes.md".to_owned(),
        mime: "text/markdown".to_owned(),
        bytes: b"# Notes".to_vec(),
    }));
    assert_eq!(state.drive.uploads[0].name, "notes.md");
    assert!(
        state
            .drive
            .uploads
            .iter()
            .any(|upload| !upload.is_settled())
    );
    let sent = calls(&mut state);
    let ticket = match sent.as_slice() {
        [
            DriveCall::Upload {
                ticket,
                name,
                parent: None,
                ..
            },
        ] if name == "notes.md" => *ticket,
        _ => panic!("{sent:?}"),
    };
    hear(
        &mut state,
        DriveAnswer::Uploaded {
            ticket,
            entry: None,
        },
    );
    drop(calls(&mut state));
    state.drive_intent(DriveIntent::Upload);
    state.file_picked(None);
    assert_eq!(calls(&mut state).len(), 0);
    assert!(
        !state
            .drive
            .uploads
            .iter()
            .any(|upload| !upload.is_settled())
    );
    state.file_picked(None);
    assert!(
        calls(&mut state).is_empty(),
        "an answer nobody asked for is dropped"
    );
}

#[test]
fn a_word_document_reads_as_markdown_without_a_web_pane_and_as_a_page_with_one() {
    let mut plain = drive();
    drop(calls(&mut plain));
    plain.drive_intent(DriveIntent::Open(at(BRIEF)));
    let sent = calls(&mut plain);
    assert!(
        sent.iter()
            .any(|call| matches!(call, DriveCall::Converted { id, .. } if id == &at(BRIEF))),
        "{sent:?}"
    );
    let (mut paged, _) = equipped();
    paged.drive_intent(DriveIntent::Open(at(BRIEF)));
    let asked = asks(&mut paged);
    assert!(
        asked.iter().any(|ask| matches!(
            ask,
            DriveRequest::Body {
                kind: DocKind::Word,
                ..
            }
        )),
        "{asked:?}"
    );
    let page = crate::scenes::drive::drive_page();
    assert!(
        page.drive_page().is_some(),
        "the host reads the page to show"
    );
    let rt = run(page, COMPACT, false);
    assert!(has(&rt, DRIVE_PAGE_FRAME_KEY));
}

#[test]
fn a_sheet_that_has_no_page_viewer_is_refused_by_name() {
    let mut state = drive();
    drop(calls(&mut state));
    state.drive_intent(DriveIntent::Open(at("d3")));
    let reader = state.drive.reader.as_ref().expect("the document is open");
    assert_eq!(
        reader.body,
        DriveBody::Failed(DriveProblem::Withheld {
            capability: DriveCapability::PageView
        })
    );
}

#[test]
fn a_made_link_is_copied_as_a_whole_address() {
    let (mut state, platform) = equipped();
    "https://acme.example".clone_into(&mut state.preferences.instance);
    state.drive_intent(DriveIntent::Open(at(NOTES)));
    state.drive_intent(DriveIntent::AskShare(at(NOTES)));
    hear(
        &mut state,
        DriveAnswer::LinkMade("/d/public/abc".to_owned()),
    );
    state.drive_intent(DriveIntent::CopyMadeLink);
    assert!(
        platform.effects().contains(&Effect::TextCopied(
            "https://acme.example/d/public/abc".to_owned()
        )),
        "{:?}",
        platform.effects()
    );
}
