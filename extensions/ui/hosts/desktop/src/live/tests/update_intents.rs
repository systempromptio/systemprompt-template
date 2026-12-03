//! Each update intent's effect on the live state: a manual check asks the
//! feed afresh and reports its outcome in a toast only while the flyout is
//! closed; Download, Cancel and Restart to update reach the tokio side with
//! the release they act on; Later closes the flyout and leaves the bar's pill
//! out; the release notes open in What's New or, with none kept, at their
//! address; the status control opens and closes the flyout; a toast's action
//! runs its intent; and the Settings switches are saved with the window.

use std::path::PathBuf;

#[path = "update_prompt.rs"]
mod prompt;

use systemprompt_ui_views::frame::{FrameIntent, StatusMark};
use systemprompt_update::{ReleaseManifest, UpdatePhase};

use systemprompt_ui_views::components::locale::{Catalogue, Locale};

use super::super::toasts::words::HostWords;
use super::super::update::{SavedUpdate, UpdateEffect};
use super::super::{Effect, intents, toasts};
use super::update_machine::{
    NEWER, app_with, checking, current, enabled, found, manifest, policy, ready, update_effects,
};

#[test]
fn a_manual_check_asks_afresh_and_reports_its_outcome_while_the_flyout_is_closed() {
    let mut app = enabled();
    intents::frame(&mut app, FrameIntent::CheckForUpdates);
    assert!(matches!(
        update_effects(&mut app)[..],
        [UpdateEffect::Check { fresh: true }]
    ));
    app.on(current());
    let shown = app.toasts.queue.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].spec.title, HostWords::UpToDate.text(Locale::En));

    let mut app = enabled();
    intents::frame(&mut app, FrameIntent::ShowStatus);
    assert!(app.update.flyout);
    intents::frame(&mut app, FrameIntent::CheckForUpdates);
    app.on(current());
    assert!(
        app.toasts.queue.is_empty(),
        "the open flyout shows the outcome"
    );
    intents::frame(&mut app, FrameIntent::ShowStatus);
    assert!(!app.update.flyout);
}

#[test]
fn a_manual_check_that_ends_ready_offers_restart_in_its_toast() {
    let mut app = enabled();
    intents::frame(&mut app, FrameIntent::CheckForUpdates);
    app.on(found(Some(PathBuf::from("/cache/updates/update-0.87.1"))));
    let id = {
        let shown = app.toasts.queue.shown();
        assert_eq!(
            shown[0].spec.title,
            HostWords::VersionReady.say(Locale::En, &[("version", NEWER)])
        );
        assert_eq!(
            shown[0].spec.undo.as_deref(),
            Some(HostWords::Restart.text(Locale::En))
        );
        shown[0].id
    };
    app.take_effects();
    toasts::open(&mut app, id);
    assert!(matches!(app.update.phase, UpdatePhase::Installing { .. }));
    assert!(matches!(
        &update_effects(&mut app)[..],
        [UpdateEffect::Install { manifest, .. }] if manifest.version == NEWER
    ));
}

#[test]
fn download_and_cancel_reach_the_tokio_side_with_their_release() {
    let saved = SavedUpdate {
        auto_download: false,
        ..SavedUpdate::default()
    };
    let mut app = app_with(saved, policy());
    app.take_effects();
    checking(&mut app);
    app.on(found(None));
    intents::frame(&mut app, FrameIntent::UpdateDownload);
    let cancel = match &update_effects(&mut app)[..] {
        [UpdateEffect::Download { manifest, cancel }] if manifest.version == NEWER => {
            cancel.clone()
        },
        other => panic!("{other:?}"),
    };
    intents::frame(&mut app, FrameIntent::UpdateCancel);
    match &update_effects(&mut app)[..] {
        [UpdateEffect::Cancel(sent)] => {
            sent.cancel();
            assert!(
                cancel.is_cancelled(),
                "the download's own flag is cancelled"
            );
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn restart_installs_the_verified_download_and_later_snoozes_the_pill() {
    let mut app = ready();
    let view = app.update_view();
    assert_eq!(
        StatusMark::of(None, &view),
        StatusMark::Pill { busy: false }
    );
    app.update.flyout = true;
    intents::frame(&mut app, FrameIntent::UpdateLater);
    assert!(app.update.snoozed && !app.update.flyout);
    assert!(matches!(
        StatusMark::of(None, &app.update_view()),
        StatusMark::Dot(_)
    ));
    intents::frame(&mut app, FrameIntent::UpdateRestart);
    match &update_effects(&mut app)[..] {
        [UpdateEffect::Install { artifact, manifest }] => {
            assert_eq!(artifact, &PathBuf::from("/cache/updates/update-0.87.1"));
            assert_eq!(manifest.version, NEWER);
        },
        other => panic!("{other:?}"),
    }
    assert_eq!(
        StatusMark::of(None, &app.update_view()),
        StatusMark::Pill { busy: true }
    );
}

#[test]
fn the_release_notes_open_in_whats_new_or_at_their_address() {
    let mut app = ready();
    intents::frame(&mut app, FrameIntent::ShowReleaseNotes);
    let shown = app
        .update
        .whats_new
        .clone()
        .unwrap_or_else(|| panic!("notes"));
    assert_eq!(shown.version, NEWER);
    app.whats_new_done();
    app.update.manifest = Some(ReleaseManifest {
        notes: None,
        notes_url: Some("https://example.com/notes".to_owned()),
        ..manifest(None)
    });
    intents::frame(&mut app, FrameIntent::ShowReleaseNotes);
    assert!(app.update.whats_new.is_none());
    assert!(matches!(
        &update_effects(&mut app)[..],
        [UpdateEffect::OpenNotes(url)] if url == "https://example.com/notes"
    ));
}

#[test]
fn the_settings_switches_are_saved_with_the_window() {
    let mut app = enabled();
    app.set_auto_download(false);
    app.set_release_notes(false);
    let saves: Vec<_> = app
        .take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::SavePrefs(prefs) => Some(prefs.update),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 2);
    assert!(!saves[1].auto_download && !saves[1].release_notes);
    assert_eq!(app.prefs().update, saves[1]);
}
