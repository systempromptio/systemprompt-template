//! The Inbox binding's reading of the library's inbox: phases to the
//! page's load, where a notification leads, and the counts.

use std::time::{Duration, SystemTime};

use systemprompt_mobile::{FeatureFault, FeaturePhase, InboxSnapshot, PushState};

use super::Route;
use super::inbox::{Lead, cause, lead, load, model};
use crate::governance::PageLoad;

fn snapshot(phase: FeaturePhase) -> InboxSnapshot {
    InboxSnapshot {
        phase,
        notifications: Vec::new(),
        unread: 3,
        unread_capped: true,
        has_next_page: true,
        push: PushState::Unregistered,
        resolved: None,
        marking: Vec::new(),
        action_fault: None,
        refreshed_at: None,
    }
}

#[test]
fn the_counts_and_the_next_page_carry_over() {
    let read = model(&snapshot(FeaturePhase::Content), SystemTime::UNIX_EPOCH);
    assert_eq!(read.load, PageLoad::Ready);
    assert_eq!(read.unread, 3);
    assert!(read.capped);
    assert!(read.more);
    assert!(read.notices.is_empty());
}

#[test]
fn a_negative_unread_count_reads_as_none() {
    let mut held = snapshot(FeaturePhase::Content);
    held.unread = -1;
    assert_eq!(model(&held, SystemTime::UNIX_EPOCH).unread, 0);
}

#[test]
fn empty_and_waiting_feeds_are_ready() {
    assert_eq!(load(&FeaturePhase::Loading), PageLoad::Loading);
    assert_eq!(load(&FeaturePhase::Empty), PageLoad::Ready);
    assert_eq!(load(&FeaturePhase::Waiting), PageLoad::Ready);
}

#[test]
// Why: an unreachable instance's stale feed reads as Offline, but its
// fault carries the client crate's TransportFailure, which this crate cannot
// name, so only the other branch is held here.
fn a_stale_feed_that_did_not_lose_the_instance_is_ready() {
    let since = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
    assert_eq!(
        load(&FeaturePhase::Stale {
            since,
            fault: FeatureFault::PolicyDenied,
        }),
        PageLoad::Ready
    );
}

#[test]
fn a_failed_first_read_says_why() {
    let fault = FeatureFault::Protocol { status: Some(500) };
    assert_eq!(
        load(&FeaturePhase::Error {
            fault: fault.clone()
        }),
        PageLoad::Failed {
            cause: cause(&fault).to_owned()
        }
    );
}

#[test]
fn a_document_wins_then_the_first_approval_or_run() {
    assert_eq!(
        lead(Some("doc-1"), &[("approval", "call-1")]),
        Lead::Document("doc-1".to_owned())
    );
    assert_eq!(
        lead(
            None,
            &[("agent", "a"), ("call", "call-1"), ("run", "ctx-1")]
        ),
        Lead::Approval("call-1".to_owned())
    );
    assert_eq!(
        lead(None, &[("session", "ctx-1")]),
        Lead::Run("ctx-1".to_owned())
    );
    assert_eq!(lead(None, &[("agent", "a")]), Lead::Feed);
}

#[test]
fn a_lead_opens_the_route_compose_names() {
    assert_eq!(
        Lead::Approval("call-1".to_owned()).route(),
        Route::parse("approvals/request/call-1").unwrap_or_else(|| Route::root("approvals"))
    );
    assert_eq!(
        Lead::Run("ctx-1".to_owned()).route().page.as_deref(),
        Some("run/ctx-1")
    );
    assert_eq!(Lead::Feed.route(), Route::root("inbox"));
}
