use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::MessageId;
use systemprompt_harness::client::screen::session_header::{
    ChangeSummary, HeaderState, RunPhase, change_summary, header_state,
};
use systemprompt_models::session::{DiffSummary, RevertMarker};

use super::support::{child, session};

#[test]
fn an_unread_session_is_loading() {
    assert_eq!(
        header_state(false, None, &RunStatus::Idle, false),
        HeaderState::Loading
    );
}

#[test]
fn a_read_but_absent_session_is_missing() {
    assert_eq!(
        header_state(true, None, &RunStatus::Idle, false),
        HeaderState::Missing
    );
}

#[test]
fn a_session_reports_its_title_run_and_changes() {
    let mut source = session(1, "  Fix the build  ", 5);
    source.summary = DiffSummary {
        additions: 4,
        deletions: 2,
        files: 1,
    };
    let HeaderState::Ready(header) = header_state(true, Some(&source), &RunStatus::Busy, false)
    else {
        panic!("expected a header");
    };
    assert_eq!(header.title.as_deref(), Some("Fix the build"));
    assert_eq!(header.run, RunPhase::Busy);
    assert_eq!(
        header.changes,
        ChangeSummary {
            additions: 4,
            deletions: 2,
            files: 1
        }
    );
    assert_eq!(change_summary(source.summary), header.changes);
    assert!(!header.reverted);
    assert!(!header.child);
    assert!(!header.failed);
}

#[test]
fn a_blank_title_is_none_and_a_seeded_session_shows_before_load() {
    let source = session(1, "   ", 5);
    let HeaderState::Ready(header) = header_state(false, Some(&source), &RunStatus::Idle, true)
    else {
        panic!("expected a header");
    };
    assert_eq!(header.title, None);
    assert!(header.failed);
}

#[test]
fn retry_reverts_and_children_are_reported() {
    let mut source = child(2, 1, "sub", 5);
    source.revert = Some(RevertMarker {
        message_id: MessageId::parse("msg_00000000000010000000000003").unwrap(),
        part_id: None,
        snapshot: None,
        diff: None,
    });
    let status = RunStatus::Retry {
        attempt: 2,
        message: "overloaded".to_owned(),
        next_ms: 1500,
    };
    let HeaderState::Ready(header) = header_state(true, Some(&source), &status, false) else {
        panic!("expected a header");
    };
    assert_eq!(
        header.run,
        RunPhase::Retry {
            attempt: 2,
            next_ms: 1500
        }
    );
    assert!(header.reverted);
    assert!(header.child);
}
