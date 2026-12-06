//! The wait for an upload that was sent and may still be assembling: read
//! every two seconds, ninety times at most, while it is open or completing;
//! its blob taken from the read that says completed; a refusal, a read that
//! fails, a spent wait and a cancel each end it.

use std::sync::atomic::{AtomicU32, Ordering};

use systemprompt_drive::{ConflictHead, DriveError};
use systemprompt_models::documents::client::DriveUpload;
use systemprompt_traits::CancellationToken;

use super::{POLL_EVERY, POLL_LIMIT, Seen, Spent, await_completion, judge, polls};

fn upload(status: &str, blob: Option<&str>, missing: &[u32]) -> DriveUpload {
    serde_json::from_value(serde_json::json!({
        "upload_id": "7b1f3c52-0000-4000-8000-000000000001",
        "name": "big.mov",
        "mime": "video/quicktime",
        "size": 9_000_000,
        "sha256": "00",
        "part_size": 4_000_000,
        "part_count": 3,
        "status": status,
        "missing_parts": missing,
        "blob_ref": blob,
        "expires_at": "2026-12-06T00:00:00Z"
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn run<A>(work: impl Future<Output = A>) -> A {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap_or_else(|e| panic!("{e}"))
        .block_on(work)
}

fn waited(
    statuses: &'static [&'static str],
    cancel: &CancellationToken,
) -> (Result<String, Spent>, u32, u32) {
    let (reads, pauses) = (AtomicU32::new(0), AtomicU32::new(0));
    let read = || {
        let at = reads.fetch_add(1, Ordering::SeqCst) as usize;
        let status = statuses
            .get(at)
            .or_else(|| statuses.last())
            .copied()
            .unwrap_or("open");
        let blob = (status == "completed").then_some("sha256:abc");
        let seen = upload(status, blob, &[]);
        async move { Ok(seen) }
    };
    let pause = || {
        pauses.fetch_add(1, Ordering::SeqCst);
        async {}
    };
    let end = run(await_completion(read, pause, cancel));
    (
        end,
        reads.load(Ordering::SeqCst),
        pauses.load(Ordering::SeqCst),
    )
}

#[test]
fn the_wait_is_two_seconds_and_ninety_reads() {
    assert_eq!(POLL_EVERY.as_secs(), 2);
    assert_eq!(POLL_LIMIT, 90);
}

#[test]
fn a_read_says_done_with_a_blob_waiting_while_open_or_completing_and_refused_otherwise() {
    assert_eq!(
        judge(&upload("completed", Some("sha256:abc"), &[])),
        Seen::Done("sha256:abc".to_owned())
    );
    assert_eq!(judge(&upload("completed", None, &[])), Seen::Refused);
    assert_eq!(judge(&upload("open", None, &[])), Seen::Waiting);
    assert_eq!(judge(&upload("completing", None, &[])), Seen::Waiting);
    assert_eq!(
        judge(&upload("open", None, &[2])),
        Seen::Refused,
        "parts still missing: nothing is assembling"
    );
    assert_eq!(judge(&upload("expired", None, &[])), Seen::Refused);
    assert_eq!(judge(&upload("failed", None, &[])), Seen::Refused);
}

#[test]
fn an_upload_that_settles_gives_its_blob_after_a_pause_before_each_read() {
    let (end, reads, pauses) = waited(
        &["completing", "completing", "completed"],
        &CancellationToken::new(),
    );
    assert_eq!(end.ok().as_deref(), Some("sha256:abc"));
    assert_eq!((reads, pauses), (3, 3));
}

#[test]
fn an_upload_still_assembling_after_ninety_reads_is_a_spent_wait() {
    let (end, reads, pauses) = waited(&["completing"], &CancellationToken::new());
    assert!(matches!(end, Err(Spent::Waited)));
    assert_eq!((reads, pauses), (POLL_LIMIT, POLL_LIMIT));
}

#[test]
fn a_refused_upload_ends_the_wait_at_that_read() {
    let (end, reads, _) = waited(
        &["completing", "expired", "completed"],
        &CancellationToken::new(),
    );
    assert!(matches!(end, Err(Spent::Refused)));
    assert_eq!(reads, 2);
}

#[test]
fn a_cancel_ends_the_wait_before_a_read() {
    let cancel = CancellationToken::new();
    cancel.cancel();
    let (end, reads, _) = waited(&["completing"], &cancel);
    assert!(matches!(end, Err(Spent::Cancelled)));
    assert_eq!(reads, 0);
}

#[test]
fn a_read_that_fails_ends_the_wait_with_its_error() {
    let end = run(await_completion(
        || async { Err(DriveError::Cancelled) },
        || async {},
        &CancellationToken::new(),
    ));
    assert!(matches!(end, Err(Spent::Read(DriveError::Cancelled))));
}

#[test]
fn only_a_timeout_a_server_error_or_a_closed_upload_is_waited_for() {
    let closed = DriveError::Conflict {
        endpoint: "POST /api/v1/uploads/{id}/complete",
        error_key: Some("upload_closed".to_owned()),
        head: ConflictHead::default(),
    };
    let other = DriveError::Conflict {
        endpoint: "POST /api/v1/uploads/{id}/complete",
        error_key: Some("hash_mismatch".to_owned()),
        head: ConflictHead::default(),
    };
    assert!(polls(&closed));
    assert!(!polls(&other));
    assert!(!polls(&DriveError::Cancelled));
}
