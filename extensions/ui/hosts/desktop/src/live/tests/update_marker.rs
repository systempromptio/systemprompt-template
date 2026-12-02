//! What the last install leaves for the next launch: the installer's
//! result read once and removed, with the notes kept for its version; a
//! failed result's cause by the installer's code; a relaunch on the pending
//! version read as installed; and the window's toast and phase for each.

use std::path::{Path, PathBuf};

use systemprompt_update::UpdatePhase;

use super::super::Event;
use super::super::update::marker::{
    self, Marker, PENDING_FILE, Pending, RESULT_FILE, keep_pending,
};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};

use super::super::toasts::words::HostWords;
use super::super::update::{SavedUpdate, UpdateEvent, strings};
use super::update_machine::{NEWER, RUNNING, app_with, policy};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-update-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

fn installer_wrote(dir: &Path, version: &str, ok: bool, code: u8) {
    let body = format!(r#"{{"version": "{version}", "ok": {ok}, "code": {code}}}"#);
    std::fs::write(dir.join(RESULT_FILE), body).unwrap_or_else(|e| panic!("{e}"));
}

fn kept(dir: &Path, version: &str) {
    let pending = Pending {
        version: version.to_owned(),
        notes: Some("## New\n- a pill".to_owned()),
    };
    keep_pending(dir, &pending).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn an_installed_result_is_read_once_with_its_notes() {
    let dir = scratch("ok");
    kept(&dir, NEWER);
    installer_wrote(&dir, NEWER, true, 0);
    let read = marker::take(&dir, NEWER);
    assert_eq!(
        read,
        Some(Marker {
            version: NEWER.to_owned(),
            ok: true,
            cause: None,
            notes: Some("## New\n- a pill".to_owned()),
        })
    );
    assert!(!dir.join(RESULT_FILE).exists() && !dir.join(PENDING_FILE).exists());
    assert_eq!(marker::take(&dir, NEWER), None, "read once");
}

#[test]
fn a_failed_result_names_its_cause_by_the_installer_code() {
    let dir = scratch("failed");
    installer_wrote(&dir, NEWER, false, 2);
    let read = marker::take(&dir, RUNNING).unwrap_or_else(|| panic!("a result"));
    assert!(!read.ok);
    assert_eq!(read.cause.as_deref(), Some(strings::RESULT_RUNNING));
    installer_wrote(&dir, NEWER, false, 1);
    let read = marker::take(&dir, RUNNING).unwrap_or_else(|| panic!("a result"));
    assert_eq!(read.cause.as_deref(), Some(strings::RESULT_FAILED));
}

#[test]
fn a_relaunch_on_the_pending_version_reads_as_installed_and_an_older_one_does_not() {
    let dir = scratch("pending");
    kept(&dir, NEWER);
    let read = marker::take(&dir, NEWER).unwrap_or_else(|| panic!("the pending release"));
    assert!(read.ok && read.notes.is_some());
    kept(&dir, NEWER);
    assert_eq!(
        marker::take(&dir, RUNNING),
        None,
        "the install did not take"
    );
    assert!(!dir.join(PENDING_FILE).exists());
}

#[test]
fn an_installed_marker_says_updated_and_a_failed_one_offers_try_again() {
    let mut app = app_with(SavedUpdate::default(), policy());
    app.take_effects();
    app.on(Event::Update(UpdateEvent::Marker(Some(Marker {
        version: RUNNING.to_owned(),
        ok: true,
        cause: None,
        notes: None,
    }))));
    let shown = app.toasts.queue.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(
        shown[0].spec.title,
        HostWords::UpdatedTo.say(Locale::En, &[("version", RUNNING)])
    );

    let mut app = app_with(SavedUpdate::default(), policy());
    app.take_effects();
    app.on(Event::Update(UpdateEvent::Marker(Some(Marker {
        version: NEWER.to_owned(),
        ok: false,
        cause: Some(strings::RESULT_RUNNING.to_owned()),
        notes: None,
    }))));
    assert_eq!(
        app.update.phase,
        UpdatePhase::Failed {
            message: strings::RESULT_RUNNING.to_owned()
        }
    );
    let shown = app.toasts.queue.shown();
    assert_eq!(
        shown[0].spec.undo.as_deref(),
        Some(HostWords::TryAgain.text(Locale::En))
    );
}
