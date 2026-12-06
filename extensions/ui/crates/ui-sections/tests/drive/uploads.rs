// Files brought in with progress, cancelled, retried and dismissed; files
// dropped; documents made of each kind; a trashed row put back; a document
// handed over, its link copied and downloaded.

use systemprompt_ui_sections::drive::model::DocKind;
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveIntent, DriveNoticeTitle, DriveProblem, DriveRequest, DriveSheet,
    UploadStage,
};

use super::{Fake, at, doc, read_of};

fn sending(fake: &mut Fake, name: &str) -> systemprompt_ui_sections::drive::Ticket {
    let ticket = fake.state.ticket();
    fake.hear(DriveAnswer::Uploading {
        ticket,
        name: name.to_owned(),
        total: 100,
    });
    ticket
}

#[test]
fn each_upload_keeps_its_own_progress_and_landing_reads_the_folder() {
    let mut fake = Fake::read();
    let one = sending(&mut fake, "a.pdf");
    let two = sending(&mut fake, "b.pdf");
    fake.hear(DriveAnswer::UploadProgress {
        ticket: two,
        sent: 40,
        total: 100,
    });
    assert_eq!(fake.state.uploads[0].sent, 0);
    assert_eq!(fake.state.uploads[1].sent, 40);
    let asked = fake.hear(DriveAnswer::Uploaded {
        ticket: one,
        entry: Some(Box::new(doc("a", "a.pdf", DocKind::Pdf))),
    });
    assert_eq!(asked, [read_of(None, "")]);
    assert_eq!(fake.state.uploads[0].stage, UploadStage::Done);
    assert!(fake.state.uploads.iter().any(|upload| !upload.is_settled()));
    fake.press(DriveIntent::DismissUploads);
    assert_eq!(fake.state.uploads.len(), 1);
}

#[test]
fn a_cancel_shows_at_once_and_a_retry_sends_it_again() {
    let mut fake = Fake::read();
    let ticket = sending(&mut fake, "a.pdf");
    assert_eq!(fake.press(DriveIntent::RetryUpload(ticket)), Vec::new());
    let asked = fake.press(DriveIntent::CancelUpload(ticket));
    assert_eq!(asked, [DriveRequest::CancelUpload(ticket)]);
    assert_eq!(fake.state.uploads[0].stage, UploadStage::Cancelled);
    assert_eq!(fake.press(DriveIntent::CancelUpload(ticket)), Vec::new());
    let asked = fake.press(DriveIntent::RetryUpload(ticket));
    assert_eq!(asked, [DriveRequest::RetryUpload(ticket)]);
    assert_eq!(fake.state.uploads[0].stage, UploadStage::Sending);
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::UploadCancel(ticket),
        problem: DriveProblem::Unreachable,
    });
    assert_eq!(fake.state.uploads[0].stage, UploadStage::Sending);
}

#[test]
fn files_dropped_upload_to_the_folder_shown_by_name() {
    let mut fake = Fake::read();
    assert_eq!(fake.press(DriveIntent::Dropped(Vec::new())), Vec::new());
    fake.press(DriveIntent::Open(at("plans")));
    let asked = fake.press(DriveIntent::Dropped(vec!["a.txt".to_owned()]));
    assert_eq!(
        asked,
        [DriveRequest::UploadFiles {
            parent: Some(at("plans")),
            names: vec!["a.txt".to_owned()],
        }]
    );
}

#[test]
fn a_document_sheet_and_deck_are_three_requests() {
    for kind in [DocKind::Markdown, DocKind::Sheet, DocKind::Slides] {
        let mut fake = Fake::read();
        fake.press(DriveIntent::AskNewDocument(kind));
        fake.state.naming.text = "Q3".to_owned();
        let asked = fake.press(DriveIntent::SubmitName);
        assert!(matches!(
            asked.as_slice(),
            [DriveRequest::CreateDocument { kind: made, name, .. }] if *made == kind && name == "Q3"
        ));
    }
    assert_eq!(DocKind::Sheet.template(), Some("blank-xlsx"));
    assert_eq!(DocKind::Pdf.template(), None);
}

#[test]
fn a_trashed_row_is_put_back_and_forgotten_by_undo() {
    let mut fake = Fake::read();
    fake.press(DriveIntent::AskTrash(at("notes")));
    fake.press(DriveIntent::ConfirmTrash);
    let asked = fake.press(DriveIntent::Restore(at("notes")));
    assert!(matches!(
        asked.as_slice(),
        [DriveRequest::Restore { id, .. }] if id == &at("notes")
    ));
    assert!(fake.state.trashed.is_none());
}

#[test]
fn a_transfer_goes_to_the_person_picked_in_the_share_sheet() {
    let mut fake = Fake::read();
    assert_eq!(fake.press(DriveIntent::Transfer(at("grace"))), Vec::new());
    fake.press(DriveIntent::AskShare(at("notes")));
    let asked = fake.press(DriveIntent::Transfer(at("grace")));
    assert_eq!(
        asked,
        [DriveRequest::Transfer {
            id: at("notes"),
            to: at("grace"),
        }]
    );
    assert!(matches!(&fake.state.sheet, DriveSheet::Share(share) if share.working));
    let asked = fake.hear(DriveAnswer::Shared);
    assert_eq!(asked, [DriveRequest::Access(at("notes"))]);
}

#[test]
fn a_link_is_copied_and_a_download_refused_is_said() {
    let mut fake = Fake::read();
    let asked = fake.press(DriveIntent::CopyLink(at("notes")));
    assert_eq!(asked, [DriveRequest::CopyLink(at("notes"))]);
    let asked = fake.press(DriveIntent::Download(at("notes")));
    assert_eq!(asked, [DriveRequest::Download(at("notes"))]);
    fake.hear(DriveAnswer::Refused {
        asked: DriveAsked::Download,
        problem: DriveProblem::Unreachable,
    });
    assert_eq!(
        fake.state.notice.map(|n| n.title),
        Some(DriveNoticeTitle::Downloaded)
    );
}
