// The bindings: client snapshots to view models, built from contract values
// the way the client reports them.

use std::time::{Duration, SystemTime};

use systemprompt_ui_phone::components::locale::Locale;

use chrono::TimeDelta;
use systemprompt_client::TransportFailure;
use systemprompt_identifiers::{AgentName, CallId, ContextId, ScheduledJobId};
use systemprompt_mobile::{
    ApprovalsSnapshot, DecisionFault, FeatureFault, FeaturePhase, InstanceFacts, PushState,
    RunDetailSnapshot, SessionEvent, SignInFault, SignInPath, SignInPhase, SignInSnapshot,
    SignInStep, StreamPhase, UpdateOffer, VersionFloors,
};
use systemprompt_models::agui::AgUiEventType;
use systemprompt_models::sessions::{
    ApprovalSession, ApprovalView, ExecutionMode, SessionProvenance, SessionState, SessionSummary,
};
use systemprompt_ui_phone::bind::{phase, push_standing, queue, run, sign_in_stage};
use systemprompt_ui_phone::model::{Connection, ListPhase, SignInProblem, SignInStage};
use systemprompt_ui_phone::{PushPermission, Screen, parse_route};
use systemprompt_ui_sections::approvals::QueueStanding;
use systemprompt_ui_sections::notifications::PushStanding;

use crate::support::now;

fn view(call: &CallId) -> ApprovalView {
    ApprovalView {
        call_id: call.clone(),
        session: Some(ApprovalSession {
            context_id: ContextId::generate(),
            agent: AgentName::try_new("builder").expect("an agent name"),
            mode: ExecutionMode::Remote,
            provenance: SessionProvenance::Instance,
        }),
        target: None,
        session_allow: true,
        input_hash: String::new(),
        rule: None,
        tool: "edit".to_owned(),
        summary: "Edit src/lib.rs".to_owned(),
        widening: None,
        requested_at: now() - TimeDelta::minutes(5),
        expires_at: now() + TimeDelta::minutes(25),
    }
}

#[test]
fn every_language_words_every_fault_with_the_same_placeholders() {
    systemprompt_ui_phone::components::locale::parity::assert_parity::<
        systemprompt_ui_phone::bind::faults::FaultWords,
    >();
}

#[test]
fn every_language_words_every_run_state_mode_and_log_kind() {
    systemprompt_ui_phone::components::locale::parity::assert_parity::<
        systemprompt_ui_phone::bind::run_words::RunWords,
    >();
}

#[test]
fn an_approval_in_flight_and_a_refused_decision_reach_the_model() {
    let call = CallId::try_new("call-1").expect("a call id");
    let snapshot = ApprovalsSnapshot {
        phase: FeaturePhase::Waiting,
        pending: vec![view(&call)],
        decided: Vec::new(),
        deciding: vec![call.clone()],
        opened: Some(call.clone()),
        decision_fault: Some(DecisionFault {
            call_id: call.clone(),
            fault: FeatureFault::PolicyDenied,
        }),
        refreshed_at: None,
    };
    let model = queue(Locale::En, &snapshot, now());
    assert_eq!(model.standing, QueueStanding::Live);
    assert_eq!(model.waiting.len(), 1);
    assert_eq!(model.waiting[0].agent, "builder");
    assert_eq!(model.waiting[0].call.0, call.to_string());
    assert_eq!(
        model.waiting[0].lapses_in_ms,
        TimeDelta::minutes(25).num_milliseconds()
    );
    let (mut state, _) = crate::support::signed_in(crate::support::COMPACT);
    systemprompt_ui_phone::bind::apply(
        &mut state,
        systemprompt_ui_phone::live::Update::Approvals(snapshot),
    );
    let (held, why) = state.approvals.fault.clone().expect("the refusal");
    assert_eq!(held.0, call.to_string());
    let why = why.text(state.locale);
    assert!(why.contains("policy"), "{why}");
}

#[test]
fn phases_map_to_what_a_screen_draws_and_a_network_fault_is_offline() {
    let since = SystemTime::UNIX_EPOCH + Duration::from_hours(500_000);
    let network = FeatureFault::Network {
        failure: TransportFailure::Connect,
    };
    assert_eq!(
        phase(Locale::En, &FeaturePhase::Loading),
        ListPhase::Loading
    );
    assert!(matches!(
        phase(
            Locale::En,
            &FeaturePhase::Error {
                fault: network.clone()
            }
        ),
        ListPhase::Error { offline: true, .. }
    ));
    assert!(matches!(
        phase(Locale::En, &FeaturePhase::Error { fault: FeatureFault::Protocol { status: Some(500) } }),
        ListPhase::Error { offline: false, ref cause } if cause.contains("500")
    ));
    assert!(matches!(
        phase(
            Locale::En,
            &FeaturePhase::Stale {
                since,
                fault: network
            }
        ),
        ListPhase::Stale { .. }
    ));
}

fn snapshot(step: SignInStep, phase: SignInPhase) -> SignInSnapshot {
    SignInSnapshot {
        default_instance: None,
        passkey_offered: false,
        step,
        phase,
        locked_instance: None,
        instance: Some(InstanceFacts {
            address: "https://acme.example".to_owned(),
            display_name: Some("Acme".to_owned()),
            sign_in_hint: None,
            attachments: None,
            floors: VersionFloors {
                ios: None,
                android: None,
            },
        }),
        signed_out: None,
    }
}

#[test]
fn sign_in_steps_become_the_card_stages() {
    the_flow_steps_become_their_stages();
    the_gated_steps_become_their_stages();
}

fn the_flow_steps_become_their_stages() {
    let options = sign_in_stage(
        Locale::En,
        &snapshot(
            SignInStep::Options {
                paths: vec![SignInPath::Browser],
            },
            SignInPhase::Content,
        ),
    );
    assert_eq!(
        options,
        SignInStage::Options {
            instance: "Acme".to_owned(),
            browser: true,
            pairing: false
        }
    );
    let refused = sign_in_stage(
        Locale::En,
        &snapshot(
            SignInStep::Pairing,
            SignInPhase::Error {
                fault: SignInFault::CodeExpired,
            },
        ),
    );
    assert!(
        matches!(refused, SignInStage::Pairing { problem: Some(ref why), .. } if why.contains("expired"))
    );
    assert_eq!(
        sign_in_stage(
            Locale::En,
            &snapshot(SignInStep::SignedIn, SignInPhase::Content)
        ),
        SignInStage::Syncing
    );
    assert_eq!(
        sign_in_stage(
            Locale::En,
            &snapshot(SignInStep::Exchanging { path: None }, SignInPhase::Waiting)
        ),
        SignInStage::Restoring {
            instance: "Acme".to_owned()
        }
    );
}

fn the_gated_steps_become_their_stages() {
    let mut locked = snapshot(SignInStep::EnterAddress, SignInPhase::Empty);
    locked.locked_instance = Some("https://acme.example".to_owned());
    assert!(matches!(
        sign_in_stage(Locale::En, &locked),
        SignInStage::Managed { ref address, checking: false, .. } if address == "https://acme.example"
    ));
    let incompatible = sign_in_stage(
        Locale::En,
        &snapshot(
            SignInStep::EnterAddress,
            SignInPhase::Error {
                fault: SignInFault::Incompatible,
            },
        ),
    );
    assert_eq!(
        incompatible,
        SignInStage::Problem(SignInProblem::Incompatible {
            missing: Vec::new()
        })
    );
    let update = sign_in_stage(
        Locale::En,
        &snapshot(
            SignInStep::BelowMinimumVersion {
                floor: "2.0.0".to_owned(),
                running: "1.0.0".to_owned(),
                update: Some(UpdateOffer {
                    app_id: "io.systemprompt".to_owned(),
                    location: "https://apps.example/systemprompt".to_owned(),
                }),
            },
            SignInPhase::Content,
        ),
    );
    assert!(matches!(
        update,
        SignInStage::Update { update: Some(ref at), .. } if at == "https://apps.example/systemprompt"
    ));
}

#[test]
fn a_route_names_a_destination_and_the_page_over_it() {
    assert_eq!(parse_route("inbox"), Some((Screen::Inbox, None)));
    assert_eq!(
        parse_route("approvals/request/call-1"),
        Some((
            Screen::Approvals,
            Some(Screen::Approval(CallId::new("call-1")))
        ))
    );
    let run = ContextId::generate();
    assert_eq!(
        parse_route(&format!("runs/{run}")),
        Some((Screen::Runs, Some(Screen::Run(run))))
    );
    assert_eq!(parse_route("runs/ctx-1"), None);
    assert_eq!(parse_route("schedules"), Some((Screen::Schedules, None)));
    assert_eq!(
        parse_route("schedules/s1"),
        Some((
            Screen::Schedules,
            Some(Screen::Schedule(ScheduledJobId::new("s1")))
        ))
    );
    assert_eq!(
        parse_route("inbox/notification/n1"),
        Some((Screen::Inbox, Some(Screen::Notice("n1".to_owned()))))
    );
    for nothing in ["", "/x", "approvals/", "nowhere", "home/x"] {
        assert_eq!(parse_route(nothing), None, "{nothing}");
    }
}

#[test]
fn the_push_line_follows_the_permission_and_the_registration() {
    let standing =
        |permission, push: &PushState| push_standing(Locale::En, permission, push, now());
    assert_eq!(standing(None, &PushState::Unregistered), None);
    assert_eq!(
        standing(Some(PushPermission::NotAsked), &PushState::Registering),
        Some(PushStanding::Ask)
    );
    assert_eq!(
        standing(Some(PushPermission::Denied), &PushState::Unregistered),
        Some(PushStanding::Denied)
    );
    assert_eq!(
        standing(Some(PushPermission::Granted), &PushState::Unregistered),
        None
    );
    assert_eq!(
        standing(Some(PushPermission::Granted), &PushState::Registering),
        Some(PushStanding::Registering)
    );
    assert_eq!(
        standing(Some(PushPermission::Granted), &PushState::Revoked),
        Some(PushStanding::Revoked { can_register: true })
    );
}

#[test]
fn a_run_streams_its_events_in_words() {
    let context = ContextId::generate();
    let at = SystemTime::UNIX_EPOCH + Duration::from_hours(500_000);
    let snapshot = RunDetailSnapshot {
        phase: FeaturePhase::Content,
        context_id: context.clone(),
        summary: Some(SessionSummary {
            context_id: context,
            title: "Fix the build".to_owned(),
            agent: AgentName::try_new("builder").expect("an agent name"),
            mode: ExecutionMode::Remote,
            provenance: SessionProvenance::Instance,
            state: SessionState::AwaitingApproval,
            pending_approvals: 1,
            archived: false,
            created_at: now(),
            updated_at: now(),
        }),
        events: vec![SessionEvent {
            seq: 7,
            turn: 0,
            kind: AgUiEventType::TextMessageContent,
            at,
            body: r#"{"type":"TEXT_MESSAGE_CONTENT","messageId":"m1","delta":"Done"}"#.to_owned(),
        }],
        stream: StreamPhase::Reconnecting { attempt: 2 },
        outputs: Vec::new(),
        cancelling: false,
        control_fault: None,
    };
    let model = run(Locale::En, &snapshot);
    assert_eq!(model.events[0].text, "Done");
    assert_eq!(model.events[0].kind, "Message");
    assert_eq!(model.connection, Connection::Reconnecting { attempt: 2 });
    let header = model.header.expect("a header");
    assert_eq!(header.state, "Waiting for approval");
    assert_eq!(header.mode, "Remote");
}

#[test]
fn a_sign_out_keeps_nothing_of_the_session_on_screen() {
    let (mut state, _) = crate::support::signed_in(crate::support::COMPACT);
    state.conversation.draft.text = "half a thought".to_owned();
    state.drive.search.text = "plans".to_owned();
    systemprompt_ui_phone::bind::signed_out(&mut state);
    assert_eq!(state.routes.root(), &Screen::SignIn);
    assert_eq!(state.user, None);
    assert_ne!(state.home.greeting, "Hello, Ada");
    assert!(
        state.conversation.draft.text.is_empty(),
        "the draft goes with the session"
    );
    assert_eq!(state.drive.search.text, "");
    assert_eq!(
        state.viewport,
        crate::support::COMPACT,
        "the device's size stays"
    );
}
