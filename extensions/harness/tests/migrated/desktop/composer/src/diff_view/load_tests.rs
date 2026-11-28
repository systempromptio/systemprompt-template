//! How a diff load lands on the changed files the panel shows.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use systemprompt_engine::workspace::{FileDiff, FileStatus};
use systemprompt_harness_views::state::rules::settle_diffs;

use crate::TestResult;

fn changed(path: &str) -> FileDiff {
    FileDiff {
        path: PathBuf::from(path),
        status: FileStatus::Modified,
        additions: 1,
        deletions: 1,
        binary: false,
        patch: "@@ -1 +1 @@\n-old\n+new\n".to_owned(),
    }
}

#[test]
fn a_failed_load_is_reported_as_a_failure_not_as_an_answer_with_no_files() {
    let mut shown: Vec<FileDiff> = Vec::new();
    assert_eq!(
        settle_diffs(&mut shown, Err("unreachable")),
        Err("unreachable")
    );
    assert!(shown.is_empty());
}

#[test]
fn an_answer_with_no_files_settles_as_no_changed_files() {
    let mut shown = vec![changed("src/lib.rs")];
    assert_eq!(settle_diffs::<_, &str>(&mut shown, Ok(Vec::new())), Ok(()));
    assert!(shown.is_empty());
}

#[test]
fn a_reload_releases_the_content_of_the_load_before() {
    let first = Arc::new(changed("src/lib.rs"));
    let mut shown = vec![Arc::clone(&first)];
    for _ in 0..3 {
        let next = vec![Arc::new(changed("src/main.rs"))];
        assert_eq!(settle_diffs::<_, &str>(&mut shown, Ok(next)), Ok(()));
        assert_eq!(shown.len(), 1);
    }
    assert_eq!(Arc::strong_count(&first), 1);
}

#[test]
fn a_thousand_changed_files_all_land_in_the_order_answered() -> TestResult {
    let answer: Vec<FileDiff> = (0..1000)
        .map(|index| changed(&format!("src/f{index:04}.rs")))
        .collect();
    let mut shown = Vec::new();
    settle_diffs::<_, &str>(&mut shown, Ok(answer))?;
    assert_eq!(shown.len(), 1000);
    assert_eq!(
        shown.first().map(|diff| diff.path.as_path()),
        Some(Path::new("src/f0000.rs"))
    );
    assert_eq!(
        shown.last().map(|diff| diff.path.as_path()),
        Some(Path::new("src/f0999.rs"))
    );
    Ok(())
}
