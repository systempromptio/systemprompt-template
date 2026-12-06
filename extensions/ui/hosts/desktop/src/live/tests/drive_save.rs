//! Download in the host: a closed save dialog saves nothing and says
//! nothing; a place that cannot be written and a document the Drive no
//! longer has are each told in the browser's notice, with their reason.

use std::path::PathBuf;

use systemprompt_ui_sections::drive::{DriveNoticeTitle, DriveProblem};
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::theme::rune::FileDialogError;
use systemprompt_ui_views::drive::browser::BrowserNotice;

use super::super::drive::ui::{DriveUiEvent, browser_page};
use super::super::platform_requests::{PlatformEffect, PlatformEvent, SaveEnd};
use super::super::{Effect, Event, LiveApp};
use super::drive_join::browsing;

fn app() -> LiveApp {
    let mut app = browsing("markdown", "text/markdown");
    app.take_effects();
    app
}

fn told(app: &LiveApp) -> Option<(String, String)> {
    match browser_page(app, 1.0).notice {
        Some(BrowserNotice::Told { title, cause }) => Some((title, cause)),
        _ => None,
    }
}

fn not_downloaded(cause: &str) -> (String, String) {
    let title = DriveNoticeTitle::Downloaded.words().text(Locale::En);
    (title.to_owned(), cause.to_owned())
}

fn saves(app: &mut LiveApp) -> usize {
    app.take_effects()
        .iter()
        .filter(|e| matches!(e, Effect::Platform(PlatformEffect::Save { .. })))
        .count()
}

#[test]
fn a_closed_save_dialog_saves_nothing_and_says_nothing() {
    let mut app = app();
    app.platform.saving = true;
    app.on(Event::Platform(PlatformEvent::Saved(SaveEnd::Cancelled)));
    assert!(!app.platform.saving, "the dialog is over");
    assert!(matches!(app.platform.saved, Some(SaveEnd::Cancelled)));
    assert_eq!(told(&app), None, "a closed dialog is not a failure");
    assert_eq!(saves(&mut app), 0, "nothing is asked to be written");
}

#[test]
fn a_saved_download_says_nothing() {
    let mut app = app();
    app.on(Event::Platform(PlatformEvent::Saved(SaveEnd::Saved(
        PathBuf::from("/tmp/Plan.md"),
    ))));
    assert_eq!(told(&app), None);
}

#[test]
fn a_place_that_cannot_be_written_is_told_as_the_downloads_notice_with_its_reason() {
    let mut app = app();
    let refusal = FileDialogError("read-only".to_owned());
    app.on(Event::Platform(PlatformEvent::Saved(SaveEnd::Failed(
        refusal.into(),
    ))));
    let reason = DriveProblem::NotSaved.text(Locale::En);
    assert_eq!(told(&app), Some(not_downloaded(&reason)));
    assert!(reason.contains("another place"), "{reason}");
}

#[test]
fn a_document_the_drive_no_longer_has_is_told_as_gone() {
    let mut app = app();
    app.on(Event::DriveUi(DriveUiEvent::DownloadMissing));
    let reason = DriveProblem::Instance(InstanceFault::Gone).text(Locale::En);
    assert_eq!(told(&app), Some(not_downloaded(&reason)));
}

#[test]
fn a_download_the_drive_gave_no_bytes_for_is_told_the_instance_did_not_answer() {
    let mut app = app();
    app.on(Event::DriveUi(DriveUiEvent::Downloaded {
        name: "Plan.md".to_owned(),
        bytes: None,
    }));
    let reason = DriveProblem::Instance(InstanceFault::Answer(None)).text(Locale::En);
    assert_eq!(told(&app), Some(not_downloaded(&reason)));
    assert_eq!(saves(&mut app), 0, "no dialog opens for nothing to save");
}

#[test]
fn bytes_the_drive_gave_open_the_save_dialog_once() {
    let mut app = app();
    app.on(Event::DriveUi(DriveUiEvent::Downloaded {
        name: "Plan.md".to_owned(),
        bytes: Some(b"# Plan".to_vec()),
    }));
    assert_eq!(told(&app), None);
    assert_eq!(saves(&mut app), 1);
}

#[test]
fn every_language_says_where_a_save_failed() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_ne!(DriveProblem::NotSaved.text(locale), "");
    }
    assert_ne!(
        DriveProblem::NotSaved.text(Locale::En),
        DriveProblem::NotSaved.text(Locale::Es)
    );
}
