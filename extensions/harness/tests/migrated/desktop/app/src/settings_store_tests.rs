//! The owner of the saved preferences: what it reads at start, which edits it
//! announces, what a failed write leaves behind, and how single fields read.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use systemprompt_harness_views::app::settings::{UiSettings, WindowGeometry};
use systemprompt_harness_views::app::settings_store::{SettingsStore, decode, encode};

use crate::TestResult;

const FILE: &str = "ui-settings.json";

static DIRS: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> TestResult<Self> {
        let n = DIRS.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("migrated-desktop-app-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Why: discard-ok: a leftover scratch folder in the temp dir fails no test.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn saved(dir: &Path, edit: impl FnOnce(&mut UiSettings)) -> TestResult {
    let mut settings = UiSettings::default();
    edit(&mut settings);
    std::fs::write(dir.join(FILE), encode(&settings)?)?;
    Ok(())
}

#[test]
fn the_saved_preferences_are_read_when_the_store_is_made() -> TestResult {
    let dir = Scratch::new()?;
    assert_eq!(
        SettingsStore::load(dir.path().join(FILE)).get(),
        UiSettings::default()
    );
    saved(dir.path(), |settings| settings.sidebar_open = false)?;
    assert!(
        !SettingsStore::load(dir.path().join(FILE))
            .get()
            .sidebar_open
    );
    Ok(())
}

#[test]
fn an_edit_that_changes_nothing_is_not_announced() -> TestResult {
    let dir = Scratch::new()?;
    let store = SettingsStore::load(dir.path().join(FILE));
    let changes = store.subscribe();
    store.update(|settings| settings.sidebar_open = true);
    assert!(!changes.has_changed()?);
    store.update(|settings| settings.sidebar_open = false);
    assert!(changes.has_changed()?);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_failed_write_keeps_the_saved_file_and_a_later_write_saves_the_newest_value() -> TestResult {
    use std::os::unix::fs::PermissionsExt;

    let dir = Scratch::new()?;
    saved(dir.path(), |_| {})?;
    let store = SettingsStore::load(dir.path().join(FILE));
    store.update(|settings| settings.sidebar_open = false);
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o555))?;
    let failed = store.flush();
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o755))?;
    assert!(failed.is_err());
    assert_eq!(
        decode(&std::fs::read(dir.path().join(FILE))?)?,
        UiSettings::default()
    );
    assert!(!store.get().sidebar_open);
    store.update(|settings| settings.verdict_enabled = false);
    store.flush()?;
    let reread = SettingsStore::load(dir.path().join(FILE)).get();
    assert!(!reread.sidebar_open);
    assert!(!reread.verdict_enabled);
    Ok(())
}

#[test]
fn every_preference_survives_a_save_and_a_load() -> TestResult {
    let dark = decode(br#"{"scheme":"dark"}"#)?.scheme();
    let dir = Scratch::new()?;
    let store = SettingsStore::load(dir.path().join(FILE));
    store.update(|settings| {
        settings.set_scheme(dark);
        settings.remember_project(Path::new("/work/one"));
        settings.remember_project(Path::new("/work/two"));
        settings.window = Some(WindowGeometry {
            x: 10.0,
            y: 20.0,
            width: 900.0,
            height: 700.0,
            maximized: true,
        });
        settings.sidebar_open = false;
        settings.verdict_enabled = false;
        settings.composer.enter_sends = false;
    });
    store.flush()?;
    assert_eq!(
        SettingsStore::load(dir.path().join(FILE)).get(),
        store.get()
    );
    assert_ne!(store.get(), UiSettings::default());
    Ok(())
}

#[test]
fn an_absent_optional_preference_stays_absent() -> TestResult {
    let read = decode(br#"{"window":null}"#)?;
    assert_eq!(read.window, None);
    assert_eq!(read.last_project, None);
    assert_eq!(decode(&encode(&read)?)?.window, None);
    Ok(())
}

#[test]
fn the_scheme_is_stored_by_name_and_an_unknown_name_reads_as_the_default() -> TestResult {
    let light = decode(br#"{"scheme":"light"}"#)?.scheme();
    let fallback = UiSettings::default().scheme();
    assert_ne!(light, fallback);
    let mut settings = UiSettings::default();
    settings.set_scheme(light);
    let bytes = encode(&settings)?;
    assert!(String::from_utf8(bytes.clone())?.contains("\"light\""));
    assert_eq!(decode(&bytes)?.scheme(), light);
    assert_eq!(decode(br#"{"scheme":"sepia"}"#)?.scheme(), fallback);
    Ok(())
}

#[test]
#[ignore = "parity ledger: one recent project of the wrong type makes the whole preferences file fail to decode instead of dropping that entry"]
fn an_invalid_recent_project_is_dropped_alone() -> TestResult {
    let read = decode(br#"{"recent_projects":["/work/one",7],"sidebar_open":false}"#)?;
    assert_eq!(
        read.recent_projects,
        vec![std::path::PathBuf::from("/work/one")]
    );
    assert!(!read.sidebar_open);
    Ok(())
}

#[test]
#[ignore = "parity ledger: a malformed section makes the whole preferences file fail to decode instead of that section taking its defaults"]
fn a_malformed_section_falls_back_alone_and_other_sections_are_kept() -> TestResult {
    let read = decode(br#"{"composer":7,"sidebar_open":false}"#)?;
    assert_eq!(read.composer, UiSettings::default().composer);
    assert!(!read.sidebar_open);
    Ok(())
}

#[test]
fn forgetting_a_project_removes_it_from_the_recents_and_the_last_project() {
    let mut settings = UiSettings::default();
    settings.remember_project(Path::new("/work/one"));
    settings.remember_project(Path::new("/work/two"));
    settings.forget_project(Path::new("/work/two"));
    assert_eq!(
        settings.recent_projects,
        vec![std::path::PathBuf::from("/work/one")]
    );
    assert_eq!(settings.last_project, None);
}

#[test]
fn a_saved_window_frame_is_kept_or_refused_whole() {
    let frame = WindowGeometry {
        x: -40.0,
        y: 0.0,
        width: 1200.0,
        height: 800.0,
        maximized: false,
    };
    assert!(frame.is_sane());
    assert!(
        !WindowGeometry {
            width: 100.0,
            ..frame
        }
        .is_sane()
    );
    assert!(
        !WindowGeometry {
            height: f32::NAN,
            ..frame
        }
        .is_sane()
    );
    assert!(
        !WindowGeometry {
            x: f32::INFINITY,
            ..frame
        }
        .is_sane()
    );
}
