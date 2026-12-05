//! The update end to end over core's scripted instance: the window's check
//! finds the release the feed serves with its notes, the window downloads
//! it (the effect carries the manifest the verified download is checked
//! against) and ends Ready, and the next run's check finds the same
//! download still verified on disk, Ready again without a second download.

use std::path::PathBuf;

use systemprompt_scripted_instance::{HarnessRelease, ScriptedInstance};
use systemprompt_update::{BearerAuth, Cancel, UpdateTarget, Watch, download_verified};

use super::super::Event;
use super::super::update::run::checked;
use super::super::update::{UpdateEffect, UpdateEvent};
use super::update_machine::{NEWER, RUNNING, checking, enabled, update_effects};

const ARTIFACT: &[u8] = b"a scripted harness build";
const NOTES: &str = "## Fixes\n- the update pill";

fn scratch() -> PathBuf {
    std::env::temp_dir().join(format!("harness-update-e2e-{}", uuid::Uuid::new_v4()))
}

#[test]
fn a_check_downloads_the_served_release_and_the_next_run_finds_it_ready() {
    // Why: discard-ok: another test may have installed the provider first.
    let _installed = rustls::crypto::ring::default_provider().install_default();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    runtime.block_on(async {
        let instance = ScriptedInstance::builder()
            .harness_release(HarnessRelease {
                version: NEWER.to_owned(),
                bytes: ARTIFACT.to_vec(),
                notes: Some(NOTES.to_owned()),
            })
            .start()
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let target =
            UpdateTarget::harness(RUNNING, instance.base_url(), None, scratch(), "harness")
                .unwrap_or_else(|e| panic!("{e}"));
        let http = reqwest::Client::new();
        let auth = BearerAuth::new(instance.pat().as_str());

        let first = checked(&http, &target, &auth, true)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(first.manifest.notes.as_deref(), Some(NOTES));
        assert!(first.staged.is_none());

        let mut app = enabled();
        checking(&mut app);
        app.on(Event::Update(UpdateEvent::Checked(Ok(first))));
        let manifest = match &update_effects(&mut app)[..] {
            [UpdateEffect::Download { manifest, .. }] => manifest.clone(),
            other => panic!("{other:?}"),
        };
        let progress = |_| {};
        let watch = Watch {
            cancel: &Cancel::new(),
            on_progress: &progress,
        };
        let artifact = download_verified(&http, &target, &auth, &manifest, watch)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(std::fs::read(&artifact).ok().as_deref(), Some(ARTIFACT));
        app.on(Event::Update(UpdateEvent::Downloaded(Ok(artifact.clone()))));
        assert!(app.update.phase.can_restart());

        let next = checked(&http, &target, &auth, false)
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(next.staged, Some(artifact));
        let mut relaunched = enabled();
        checking(&mut relaunched);
        relaunched.on(Event::Update(UpdateEvent::Checked(Ok(next))));
        assert!(relaunched.update.phase.can_restart());
        assert_eq!(update_effects(&mut relaunched).len(), 0);
    });
}
