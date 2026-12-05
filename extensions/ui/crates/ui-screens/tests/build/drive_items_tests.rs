use systemprompt::drive::error::DriveError;
use systemprompt_models::documents::client::{DriveComment, DriveFolder};
use systemprompt_ui_screens::build::drive::{DriveFailure, comment_threads, folder_tree};

use super::drive_support::folder_id;
use crate::support::TestResult;

fn folder(n: u32, name: &str, parent: Option<u32>) -> TestResult<DriveFolder> {
    Ok(serde_json::from_value(serde_json::json!({
        "id": folder_id(n).to_string(),
        "name": name,
        "parent_id": parent.map(|p| folder_id(p).to_string()),
        "owner_user_id": "user-1",
        "created_at": "2026-01-01T00:00:00Z",
        "updated_at": "2026-01-01T00:00:00Z",
    }))?)
}

fn comment(n: u32, parent: Option<u32>, at: &str, resolved: bool) -> TestResult<DriveComment> {
    let id = |n: u32| format!("20000000-0000-4000-8000-{n:012}");
    Ok(serde_json::from_value(serde_json::json!({
        "id": id(n),
        "author_user_id": "user-1",
        "body": "note",
        "parent_id": parent.map(id),
        "created_at": at,
        "resolved_at": resolved.then_some("2026-02-01T00:00:00Z"),
    }))?)
}

#[test]
fn folders_nest_under_known_parents_and_sort_by_name() -> TestResult {
    let tree = folder_tree(&[
        folder(1, "reports", None)?,
        folder(2, "2026", Some(1))?,
        folder(3, "Archive", Some(99))?,
    ]);
    let names: Vec<&str> = tree.iter().map(|node| node.name.as_str()).collect();
    assert_eq!(names, vec!["Archive", "reports"]);
    assert_eq!(tree[1].children[0].name, "2026");
    Ok(())
}

#[test]
fn replies_gather_under_their_root_oldest_first() -> TestResult {
    let threads = comment_threads(vec![
        comment(3, Some(1), "2026-01-03", false)?,
        comment(1, None, "2026-01-01", true)?,
        comment(2, Some(1), "2026-01-02", false)?,
        comment(4, Some(9), "2026-01-04", false)?,
    ]);
    assert_eq!(threads.len(), 2);
    assert!(threads[0].root.resolved_at.is_some());
    let replies: Vec<&str> = threads[0]
        .replies
        .iter()
        .map(|reply| reply.created_at.as_str())
        .collect();
    assert_eq!(replies, vec!["2026-01-02", "2026-01-03"]);
    assert!(!threads[1].root.resolved_at.is_some());
    Ok(())
}

#[test]
fn drive_errors_reduce_to_a_failure_kind() {
    assert_eq!(
        DriveFailure::from(&DriveError::Cancelled),
        DriveFailure::Cancelled
    );
}
