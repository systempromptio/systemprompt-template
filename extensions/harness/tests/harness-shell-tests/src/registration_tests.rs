//! The decisions around registering the desktop entry: the executable it
//! names, whether to claim the scheme, whether a system entry exists, the
//! validation of the app id and scheme, and writing only what changed.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use systemprompt_harness_shell::app::desktop_entry::{
    self, DesktopEntry, EntryError, HandlerDecision, choose_executable, system_data_dirs,
    validate_app_id, validate_scheme, write_if_changed,
};

use crate::TestResult;

const ENTRY: DesktopEntry<'static> = DesktopEntry {
    name: "systemprompt Harness Dev",
    app_id: "io.systemprompt.harness.dev",
    scheme: "sp-harness-dev",
    executable: "/opt/harness/bin/harness",
};

const MOUNTED: &str = "/tmp/.mount_harnessX/usr/bin/harness";

fn os(value: &str) -> Option<&OsStr> {
    Some(OsStr::new(value))
}

fn chosen(current: &str, image: Option<&OsStr>, dir: Option<&OsStr>) -> TestResult<PathBuf> {
    Ok(choose_executable(Path::new(current), image, dir)?)
}

// Why: these paths are absolute only where '/' is a root; the registration
// they feed runs on Linux alone.
#[cfg(unix)]
#[test]
fn the_image_is_named_when_the_executable_runs_from_it() -> TestResult {
    let path = chosen(
        MOUNTED,
        os("/home/u/Harness.AppImage"),
        os("/tmp/.mount_harnessX"),
    )?;
    assert_eq!(path, Path::new("/home/u/Harness.AppImage"));
    Ok(())
}

#[test]
fn an_image_variable_without_its_directory_is_ignored() -> TestResult {
    let path = chosen(
        "/opt/harness/bin/harness",
        os("/home/u/Other.AppImage"),
        None,
    )?;
    assert_eq!(path, Path::new("/opt/harness/bin/harness"));
    Ok(())
}

#[test]
fn an_image_inherited_from_another_process_is_ignored() -> TestResult {
    let path = chosen(
        "/opt/harness/bin/harness",
        os("/home/u/Other.AppImage"),
        os("/tmp/.mount_otherY"),
    )?;
    assert_eq!(path, Path::new("/opt/harness/bin/harness"));
    Ok(())
}

#[test]
fn empty_relative_or_root_image_variables_are_ignored() -> TestResult {
    for (image, dir) in [
        (os(""), os("/tmp/.mount_harnessX")),
        (os("Harness.AppImage"), os("/tmp/.mount_harnessX")),
        (os("/home/u/Harness.AppImage"), os("")),
        (os("/home/u/Harness.AppImage"), os("/")),
        (os("/home/u/Harness.AppImage"), os("tmp/.mount_harnessX")),
        (None, os("/tmp/.mount_harnessX")),
        (None, None),
    ] {
        assert_eq!(chosen(MOUNTED, image, dir)?, Path::new(MOUNTED));
    }
    Ok(())
}

#[test]
fn a_deleted_executable_is_refused() {
    let result = choose_executable(Path::new("/opt/harness/bin/harness (deleted)"), None, None);
    assert!(matches!(result, Err(EntryError::DeletedExecutable(_))));
}

#[test]
fn the_scheme_is_claimed_only_when_no_handler_is_set() {
    assert_eq!(ENTRY.handler_decision(Some("")), HandlerDecision::Claim);
    assert_eq!(ENTRY.handler_decision(Some("\n")), HandlerDecision::Claim);
    assert_eq!(
        ENTRY.handler_decision(Some("io.systemprompt.harness.dev.desktop\n")),
        HandlerDecision::AlreadyHandler
    );
    assert_eq!(
        ENTRY.handler_decision(Some("org.example.browser.desktop\n")),
        HandlerDecision::OtherHandler
    );
    assert_eq!(ENTRY.handler_decision(None), HandlerDecision::Unknown);
}

// Why: these paths are absolute only where '/' is a root; the registration
// they feed runs on Linux alone.
#[cfg(unix)]
#[test]
fn system_data_directories_default_and_drop_relative_entries() {
    let default = [
        PathBuf::from("/usr/local/share"),
        PathBuf::from("/usr/share"),
    ];
    assert_eq!(system_data_dirs(None), default);
    assert_eq!(system_data_dirs(os("")), default);
    assert_eq!(
        system_data_dirs(os("/opt/share:relative::/usr/share")),
        [PathBuf::from("/opt/share"), PathBuf::from("/usr/share")]
    );
}

// Why: these paths are absolute only where '/' is a root; the registration
// they feed runs on Linux alone.
#[cfg(unix)]
#[test]
fn a_system_entry_of_the_same_name_is_found() {
    let data = Path::new("/home/u/.local/share");
    let dirs = system_data_dirs(None);
    let installed = Path::new("/usr/share/applications/io.systemprompt.harness.dev.desktop");
    assert_eq!(
        ENTRY.system_entry(data, &dirs, |path| path == installed),
        Some(installed.to_path_buf())
    );
    assert_eq!(ENTRY.system_entry(data, &dirs, |_| false), None);
    let own = [data.to_path_buf()];
    assert_eq!(ENTRY.system_entry(data, &own, |_| true), None);
}

#[test]
fn schemes_follow_rfc_3986() {
    for scheme in ["sp-harness", "sp-harness-dev", "a", "x+y.z-1"] {
        assert!(validate_scheme(scheme).is_ok(), "{scheme}");
    }
    for scheme in ["", "1sp", "-sp", "sp/x", "sp;x", "sp x", "sp:", "spé"] {
        assert!(
            matches!(validate_scheme(scheme), Err(EntryError::InvalidScheme(_))),
            "{scheme}"
        );
    }
}

#[test]
fn app_ids_are_reverse_dns_names() {
    for app_id in [
        "io.systemprompt.harness",
        "io.systemprompt.harness.dev",
        "a_b-c.d",
    ] {
        assert!(validate_app_id(app_id).is_ok(), "{app_id}");
    }
    for app_id in ["", ".io", "io.", "io..x", "../x", "io/x", "io x", "io;x"] {
        assert!(
            matches!(validate_app_id(app_id), Err(EntryError::InvalidAppId(_))),
            "{app_id}"
        );
    }
    let bad = DesktopEntry {
        app_id: "../escape",
        ..ENTRY
    };
    assert!(bad.validate().is_err());
    assert!(ENTRY.validate().is_ok());
}

#[test]
fn a_file_is_written_once_and_its_parent_is_created() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = ENTRY.entry_path(root.path());
    assert!(write_if_changed(&path, b"one")?);
    assert_eq!(std::fs::read(&path)?, b"one");
    assert!(!write_if_changed(&path, b"one")?);
    assert!(write_if_changed(&path, b"two")?);
    assert_eq!(std::fs::read(&path)?, b"two");
    let applications = desktop_entry::applications_dir(root.path());
    let names: Vec<_> = std::fs::read_dir(applications)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<Result<_, _>>()?;
    assert_eq!(names, [OsStr::new("io.systemprompt.harness.dev.desktop")]);
    Ok(())
}

#[test]
fn an_unchanged_file_is_not_rewritten() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("entry.desktop");
    std::fs::write(&path, b"same")?;
    let before = std::fs::metadata(&path)?.modified()?;
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert!(!write_if_changed(&path, b"same")?);
    assert_eq!(std::fs::metadata(&path)?.modified()?, before);
    Ok(())
}
