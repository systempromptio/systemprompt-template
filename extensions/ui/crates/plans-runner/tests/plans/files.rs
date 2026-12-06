use std::fs;

use systemprompt_plans_runner::files::{Kept, changed, merge, root, snapshot};
use systemprompt_device_members::routines::plans::FileChange;

fn file(path: &str, add: Option<u64>) -> FileChange {
    FileChange {
        path: path.to_owned(),
        add,
        del: add.map(|_| 0),
    }
}

#[test]
fn a_snapshot_sees_what_a_phase_wrote_and_skips_build_folders() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("kept.txt"), "a").unwrap();
    fs::create_dir_all(dir.path().join("target")).unwrap();
    let before = snapshot(dir.path());
    fs::write(dir.path().join("new.txt"), "b").unwrap();
    fs::write(dir.path().join("target/out"), "c").unwrap();
    let read = changed(&before, &snapshot(dir.path()));
    assert_eq!(read, vec![file("new.txt", None)]);
}

#[test]
fn the_root_is_the_folder_holding_git() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::create_dir_all(dir.path().join("a/b")).unwrap();
    assert_eq!(
        root(&dir.path().join("a/b")),
        fs::canonicalize(dir.path()).unwrap()
    );
}

#[test]
fn a_read_of_the_same_session_never_shrinks_what_was_counted() {
    let kept = Kept {
        files: vec![file("a.rs", Some(10))],
        files_before: Vec::new(),
        files_session: Some("s1".to_owned()),
    };
    let poorer = merge(&kept, &[file("a.rs", Some(4))], "s1");
    assert_eq!(poorer.files, vec![file("a.rs", Some(10))]);
    let uncounted = merge(&kept, &[file("a.rs", None)], "s1");
    assert_eq!(uncounted.files, vec![file("a.rs", Some(10))]);
}

#[test]
fn a_read_of_a_new_session_adds_to_everything_kept() {
    let kept = Kept {
        files: vec![file("a.rs", Some(10))],
        files_before: Vec::new(),
        files_session: Some("s1".to_owned()),
    };
    let next = merge(&kept, &[file("a.rs", Some(4)), file("b.rs", None)], "s2");
    assert_eq!(next.files, vec![file("a.rs", Some(14)), file("b.rs", None)]);
    assert_eq!(next.files_before, vec![file("a.rs", Some(10))]);
    assert_eq!(next.files_session.as_deref(), Some("s2"));
}
