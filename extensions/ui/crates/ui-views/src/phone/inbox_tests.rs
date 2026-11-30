//! The Inbox binding's reading of the library's inbox: phases to the
//! page's load, the push line, a notification opened by its id and led on
//! by the library's resolve, and the counts.

use std::time::{Duration, SystemTime};

use systemprompt_mobile::{
    Destination as Place, Feature, FeatureFault, FeaturePhase, InboxSnapshot, NotificationId,
    PushState, PushTokenRefusal, Resolution, ResolutionOutcome, TransportFailure,
};
use systemprompt_screens::governance::Ago;

use super::inbox::{InboxAsk, Lead, cause, model, opened_by, opening_route, receive};
use super::inbox_flow::{dispatch, page_model};
use super::phase::OFFLINE;
use super::{HostAction, PhoneSession, PhoneShell, PushPermission, Route};
use crate::governance::PageLoad;
use crate::notifications::{NotificationIntent, NotificationOpening as Opening, PushBanner};
use crate::transcript::RowRef;

const NOTIFICATION: &str = "6f1c2a3b-4d5e-4f60-8a71-92b3c4d5e6f7";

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

fn shell() -> PhoneShell {
    let mut shell = PhoneShell::default();
    shell.set_session(PhoneSession {
        signed_in: true,
        admitted: vec![Feature::Inbox],
        ..PhoneSession::default()
    });
    shell
}

fn row() -> RowRef {
    RowRef(NOTIFICATION.to_owned())
}

fn resolved(outcome: ResolutionOutcome) -> InboxSnapshot {
    let Ok(notification) = NotificationId::try_new(NOTIFICATION) else {
        panic!("the fixture's id is a notification id");
    };
    InboxSnapshot {
        resolved: Some(Resolution {
            notification,
            outcome,
        }),
        ..snapshot(FeaturePhase::Content)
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
    assert_eq!(read.action_failed, None);
}

#[test]
fn a_negative_unread_count_reads_as_none() {
    let mut held = snapshot(FeaturePhase::Content);
    held.unread = -1;
    assert_eq!(model(&held, SystemTime::UNIX_EPOCH).unread, 0);
}

#[test]
fn an_empty_feed_is_empty_and_a_waiting_one_keeps_its_rows() {
    let at = SystemTime::UNIX_EPOCH;
    assert_eq!(
        model(&snapshot(FeaturePhase::Loading), at).load,
        PageLoad::Loading
    );
    assert_eq!(
        model(&snapshot(FeaturePhase::Empty), at).load,
        PageLoad::Empty
    );
    assert_eq!(
        model(&snapshot(FeaturePhase::Waiting), at).load,
        PageLoad::Ready
    );
}

#[test]
fn a_stale_feed_says_when_and_why() {
    let since = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
    let now = since + Duration::from_secs(120);
    let refused = FeaturePhase::Stale {
        since,
        fault: FeatureFault::PolicyDenied,
    };
    assert_eq!(
        model(&snapshot(refused), now).load,
        PageLoad::Stale {
            since: Ago::Minutes(2),
            cause: cause(&FeatureFault::PolicyDenied).to_owned(),
        }
    );
    let offline = FeaturePhase::Stale {
        since,
        fault: FeatureFault::Network {
            failure: TransportFailure::Timeout,
        },
    };
    assert_eq!(
        model(&snapshot(offline), now).load,
        PageLoad::Stale {
            since: Ago::Minutes(2),
            cause: OFFLINE.to_owned(),
        }
    );
}

#[test]
fn a_failed_first_read_says_why() {
    let fault = FeatureFault::Protocol { status: Some(500) };
    assert_eq!(
        model(
            &snapshot(FeaturePhase::Error {
                fault: fault.clone()
            }),
            SystemTime::UNIX_EPOCH
        )
        .load,
        PageLoad::Failed {
            cause: cause(&fault).to_owned()
        }
    );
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
    assert_eq!(Lead::of(&Place::Feed), Some(Lead::Feed));
    assert_eq!(Lead::of(&Place::Unknown), None);
}

#[test]
fn a_notification_is_opened_by_its_id() {
    assert_eq!(opened_by(&opening_route(&row())), Some(row()));
    assert_eq!(opened_by(&Route::root("inbox")), None);
    let elsewhere = Route::parse("runs/notification/x").unwrap_or_else(|| Route::root("runs"));
    assert_eq!(opened_by(&elsewhere), None);
}

#[test]
fn the_push_line_asks_first_then_follows_the_token() {
    let mut shell = shell();
    receive(
        &mut shell,
        snapshot(FeaturePhase::Content),
        SystemTime::UNIX_EPOCH,
    );
    assert_eq!(
        page_model(&shell).push,
        None,
        "no permission reported, no push"
    );
    shell.platform.push_permission = Some(PushPermission::NotAsked);
    assert_eq!(page_model(&shell).push, Some(PushBanner::Ask));
    dispatch(&mut shell, NotificationIntent::AllowPush);
    assert!(
        shell
            .take_actions()
            .contains(&HostAction::RequestPushPermission)
    );
    shell.platform.push_permission = Some(PushPermission::Denied);
    assert_eq!(page_model(&shell).push, Some(PushBanner::Denied));
    shell.platform.push_permission = Some(PushPermission::Granted);
    super::inbox::permission_changed(&mut shell);
    assert!(shell.take_actions().contains(&HostAction::RequestPushToken));
    shell.platform.push_token = Some(None);
    assert_eq!(page_model(&shell).push, Some(PushBanner::Unavailable));
    shell.platform.push_token = Some(Some("fcm-1".to_owned()));
    super::inbox::token_issued(&mut shell);
    assert!(
        shell
            .take_actions()
            .contains(&HostAction::Inbox(InboxAsk::RegisterPush(
                "fcm-1".to_owned()
            )))
    );
    let mut refused = snapshot(FeaturePhase::Content);
    refused.push = PushState::Refused {
        refusal: PushTokenRefusal::Empty,
    };
    receive(&mut shell, refused, SystemTime::UNIX_EPOCH);
    assert_eq!(page_model(&shell).push, Some(PushBanner::Refused));
}

#[test]
fn opening_a_notification_resolves_it_and_says_why_it_cannot_lead_on() {
    let mut shell = shell();
    receive(
        &mut shell,
        snapshot(FeaturePhase::Content),
        SystemTime::UNIX_EPOCH,
    );
    dispatch(&mut shell, NotificationIntent::Open(row()));
    assert_eq!(shell.stack.top(), Some(&opening_route(&row())));
    super::inbox::follow(&mut shell);
    assert!(
        shell
            .take_actions()
            .contains(&HostAction::Inbox(InboxAsk::Resolve(row())))
    );
    assert_eq!(page_model(&shell).opening, Some(Opening::Resolving));
    let failed = FeatureFault::Network {
        failure: TransportFailure::Connect,
    };
    receive(
        &mut shell,
        resolved(ResolutionOutcome::Failed {
            fault: failed.clone(),
        }),
        SystemTime::UNIX_EPOCH,
    );
    assert_eq!(
        page_model(&shell).opening,
        Some(Opening::Failed {
            cause: cause(&failed).to_owned()
        })
    );
    receive(
        &mut shell,
        resolved(ResolutionOutcome::Leads {
            destination: Place::Unknown,
        }),
        SystemTime::UNIX_EPOCH,
    );
    assert_eq!(page_model(&shell).opening, Some(Opening::Unknown));
}

#[test]
fn a_notification_that_leads_to_the_feed_lands_on_it() {
    let mut shell = shell();
    receive(
        &mut shell,
        snapshot(FeaturePhase::Content),
        SystemTime::UNIX_EPOCH,
    );
    dispatch(&mut shell, NotificationIntent::Open(row()));
    super::inbox::follow(&mut shell);
    drop(shell.take_actions());
    receive(
        &mut shell,
        resolved(ResolutionOutcome::Leads {
            destination: Place::Feed,
        }),
        SystemTime::UNIX_EPOCH,
    );
    assert_eq!(shell.stack.top(), Some(&Route::root("inbox")));
    assert!(
        shell
            .take_actions()
            .contains(&HostAction::Inbox(InboxAsk::ClearResolution(row())))
    );
}
