//! The Approvals binding's reading of the library's queue: phases to the
//! page's load, a request the queue does not hold, the route it follows and
//! the answers a card sends.

use std::time::{Duration, SystemTime};

use systemprompt_mobile::{ApprovalsSnapshot, CallId, DecisionFault, FeatureFault, FeaturePhase};
use systemprompt_screens::governance::Ago;

use super::approvals::{
    ApprovalsAsk, ApprovalsSlot, CardIntent, Decision, REASON, answer, follow_route, receive,
    request_of, request_route,
};
use super::approvals_card::{CardPage, card};
use super::approvals_model::{cause, load};
use super::{HostAction, PhoneShell, Route};
use crate::governance::PageLoad;
use crate::transcript::ApprovalOutcome as RecordOutcome;

const CALL: &str = "call-1";

fn snapshot(phase: FeaturePhase) -> ApprovalsSnapshot {
    ApprovalsSnapshot {
        phase,
        pending: Vec::new(),
        decided: Vec::new(),
        deciding: Vec::new(),
        opened: None,
        decision_fault: None,
        refreshed_at: None,
    }
}

fn faulted(fault: FeatureFault) -> ApprovalsSnapshot {
    let mut held = snapshot(FeaturePhase::Content);
    held.decision_fault = Some(DecisionFault {
        call_id: CallId::new(CALL),
        fault,
    });
    held
}

fn shell_with(held: ApprovalsSnapshot) -> PhoneShell {
    let mut shell = PhoneShell::default();
    receive(&mut shell, held, SystemTime::UNIX_EPOCH);
    shell
}

fn asks(shell: &mut PhoneShell) -> Vec<ApprovalsAsk> {
    shell
        .take_actions()
        .into_iter()
        .filter_map(|action| match action {
            HostAction::Approvals(ask) => Some(ask),
            _ => None,
        })
        .collect()
}

#[test]
fn each_phase_is_a_state_of_the_page() {
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(600);
    assert_eq!(load(&FeaturePhase::Loading, now), PageLoad::Loading);
    assert_eq!(load(&FeaturePhase::Empty, now), PageLoad::Empty);
    assert_eq!(load(&FeaturePhase::Waiting, now), PageLoad::Ready);
    let fault = FeatureFault::PolicyDenied;
    assert_eq!(
        load(
            &FeaturePhase::Stale {
                since: now - Duration::from_secs(120),
                fault: fault.clone(),
            },
            now
        ),
        PageLoad::Stale {
            since: Ago::Minutes(2),
            cause: cause(&fault).to_owned(),
        }
    );
    assert_eq!(
        load(
            &FeaturePhase::Error {
                fault: fault.clone()
            },
            now
        ),
        PageLoad::Failed {
            cause: cause(&fault).to_owned()
        }
    );
}

#[test]
fn a_request_not_yet_read_is_loading_then_not_found_or_failed() {
    let slot = ApprovalsSlot::new(snapshot(FeaturePhase::Loading), SystemTime::UNIX_EPOCH);
    assert_eq!(card(&slot, CALL), CardPage::Loading);
    let gone = ApprovalsSlot::new(
        faulted(FeatureFault::NotFound { error_key: None }),
        SystemTime::UNIX_EPOCH,
    );
    assert!(matches!(
        card(&gone, CALL),
        CardPage::Settled(held) if held.outcome == RecordOutcome::NotFound
    ));
    let fault = FeatureFault::Protocol { status: Some(500) };
    let failed = ApprovalsSlot::new(faulted(fault.clone()), SystemTime::UNIX_EPOCH);
    assert_eq!(
        card(&failed, CALL),
        CardPage::Failed(cause(&fault).to_owned())
    );
}

#[test]
fn a_request_route_names_its_call() {
    assert_eq!(request_of(&request_route(CALL)), Some(CALL));
    assert_eq!(request_of(&Route::root("approvals")), None);
    let elsewhere = Route {
        destination: "inbox".to_owned(),
        page: Some(format!("request/{CALL}")),
    };
    assert_eq!(request_of(&elsewhere), None);
}

#[test]
fn opening_a_request_holds_it_and_leaving_releases_it() {
    let mut shell = shell_with(snapshot(FeaturePhase::Content));
    shell.stack.open(request_route(CALL));
    shell.drafts.entry(REASON).or_default().text = "too broad".to_owned();
    follow_route(&mut shell, SystemTime::UNIX_EPOCH);
    assert_eq!(asks(&mut shell), [ApprovalsAsk::Open(CALL.to_owned())]);
    follow_route(&mut shell, SystemTime::UNIX_EPOCH);
    assert!(asks(&mut shell).is_empty());
    assert!(shell.stack.pop());
    follow_route(&mut shell, SystemTime::UNIX_EPOCH);
    assert_eq!(asks(&mut shell), [ApprovalsAsk::ReleaseOpened]);
    assert!(!shell.drafts.contains_key(REASON));
}

#[test]
fn a_denial_carries_its_reason_and_an_allow_for_the_session_is_confirmed_first() {
    let mut shell = shell_with(snapshot(FeaturePhase::Content));
    answer(
        &mut shell,
        CardIntent::Deny {
            call: CALL.to_owned(),
            feedback: Some("too broad".to_owned()),
        },
    );
    answer(&mut shell, CardIntent::Widen(CALL.to_owned()));
    let confirming = shell
        .slots
        .get::<ApprovalsSlot>("approvals")
        .and_then(|slot| slot.confirming.clone());
    assert_eq!(confirming.as_deref(), Some(CALL));
    answer(&mut shell, CardIntent::ConfirmWiden(CALL.to_owned()));
    assert_eq!(
        asks(&mut shell),
        [
            ApprovalsAsk::Decide {
                call: CALL.to_owned(),
                decision: Decision::Deny {
                    feedback: Some("too broad".to_owned())
                },
            },
            ApprovalsAsk::Decide {
                call: CALL.to_owned(),
                decision: Decision::AllowForSession,
            },
        ]
    );
}
