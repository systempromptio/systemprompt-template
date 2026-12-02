//! Every row of the touch table names a control the phone views draw: each
//! screen drawn in the state that shows its controls, and every named key
//! found in one of those trees.

use std::time::SystemTime;

use systemprompt_mobile::{ApprovalsSnapshot, CallId, DecisionFault, FeatureFault, FeaturePhase};
use systemprompt_screens::tools::PermissionRequest;
use systemprompt_ui_components::theme::rune::{Cx, El, Env, Runtime, TextEdit, col};
use systemprompt_ui_components::theme::{Embedded, UiTheme, current, install};

use super::super::PhoneShell;
use super::super::approvals::receive;
use super::super::approvals_answers::request_card;
use super::super::approvals_card::card_page;
use super::touch_reaches;
use crate::approvals::{ApprovalsModel, WaitingApproval};
use crate::frame::SizeClass;
use crate::governance::PageLoad;
use crate::runs::{
    AgentChoice, AgentsModel, CancelModel, ScheduleFields, ScheduleItem, SchedulesModel,
    StartFields, StartMode, StartModel, StartPhase,
};
use crate::transcript::{ApprovalFacts, ApprovalPhase, PendingApproval, RowRef};

const CALL: &str = "call-1";
// Why: the ids the fixtures key their rows by, which complete a row stem.
const IDS: [&str; 4] = [CALL, "scout", "sch-1", "0"];
const PHONE: (f32, f32) = (390.0, 844.0);

#[derive(Default)]
struct Fields {
    a: TextEdit,
    b: TextEdit,
    c: TextEdit,
}

fn a(f: &mut Fields) -> &mut TextEdit {
    &mut f.a
}
fn b(f: &mut Fields) -> &mut TextEdit {
    &mut f.b
}
fn c(f: &mut Fields) -> &mut TextEdit {
    &mut f.c
}
fn ignore<I>(_: &mut Fields, _: I) {}
fn nothing(_: &mut Fields) {}

// Why: every key drawn, each with the keys of its ancestors, from a view
// built once over a still state.
fn keys<S: 'static>(state: S, view: fn(&S, &mut Cx<S>) -> El) -> Vec<(String, String)> {
    let mut rt = Runtime::new(state, view, PHONE, Env::new(false, 3.0));
    rt.frame(0.0);
    rt.elements()
        .into_iter()
        .filter_map(|e| Some((e.key?, e.path)))
        .collect()
}

fn pending(phase: ApprovalPhase) -> PendingApproval {
    let mut held = PendingApproval::new(
        CALL,
        PermissionRequest {
            permission: "read".to_owned(),
            patterns: vec!["src/**".to_owned()],
            always: vec!["src/**".to_owned()],
            title: "Read src".to_owned(),
            metadata: Default::default(),
        },
        ApprovalFacts {
            agent: Some("scout".to_owned()),
            rule: None,
            lapses_in_ms: Some(60_000),
            decided_at_ms: None,
        },
    );
    held.phase = phase;
    held
}

fn approvals(_: &Fields, _: &mut Cx<Fields>) -> El {
    let t = current().tokens(false);
    let ready = ApprovalsModel {
        load: PageLoad::Ready,
        waiting: vec![WaitingApproval {
            call: RowRef(CALL.to_owned()),
            tool: "read".to_owned(),
            summary: "src".to_owned(),
            agent: "scout".to_owned(),
            lapses_in_ms: 60_000,
        }],
        recent: Vec::new(),
    };
    let failed = ApprovalsModel {
        load: PageLoad::Failed {
            cause: "down".to_owned(),
        },
        ..ApprovalsModel::default()
    };
    col()
        .child(crate::approvals::approvals(
            t,
            &ready,
            SizeClass::Compact,
            ignore,
        ))
        .child(crate::approvals::approvals(
            t,
            &failed,
            SizeClass::Compact,
            ignore,
        ))
}

fn cards(shell: &PhoneShell, _: &mut Cx<PhoneShell>) -> El {
    let t = current().tokens(false);
    col()
        .child(request_card(
            t,
            shell,
            None,
            &pending(ApprovalPhase::Asking),
            SizeClass::Compact,
        ))
        .child(request_card(
            t,
            shell,
            None,
            &pending(ApprovalPhase::Widening),
            SizeClass::Compact,
        ))
        .child(card_page(t, shell, CALL, SizeClass::Compact))
}

fn runs(f: &Fields, _: &mut Cx<Fields>) -> El {
    let t = current().tokens(false);
    let size = SizeClass::Compact;
    let agents = AgentsModel {
        load: PageLoad::Ready,
        agents: vec![AgentChoice {
            name: "scout".to_owned(),
            description: String::new(),
        }],
        chosen: None,
    };
    let down = AgentsModel {
        load: PageLoad::Failed {
            cause: "down".to_owned(),
        },
        ..AgentsModel::default()
    };
    let start = |phase| StartModel {
        agents: vec!["scout".to_owned()],
        agent: Some(0),
        mode: StartMode::Available,
        phase,
    };
    let fields = || StartFields {
        prompt: &f.a,
        repository: &f.b,
        git_ref: &f.c,
        prompt_lens: a,
        repository_lens: b,
        git_ref_lens: c,
        send: ignore,
    };
    let started = StartPhase::Started {
        title: "Run".to_owned(),
    };
    col()
        .child(crate::runs::agents(t, &agents, size, ignore, nothing))
        .child(crate::runs::agents(t, &down, size, ignore, nothing))
        .child(crate::runs::start_sheet(
            t,
            &start(StartPhase::Editing),
            fields(),
            size,
        ))
        .child(crate::runs::start_sheet(t, &start(started), fields(), size))
        .child(crate::runs::cancel_card(
            t,
            &CancelModel::default(),
            size,
            ignore,
        ))
        .child(schedules(f))
}

fn schedules(f: &Fields) -> El {
    let t = current().tokens(false);
    let item = ScheduleItem {
        key: RowRef("sch-1".to_owned()),
        name: "Nightly".to_owned(),
        agent: "scout".to_owned(),
        cadence: "daily".to_owned(),
        paused: None,
        next: None,
        last: None,
        changing: false,
    };
    let fields = ScheduleFields {
        name: &f.a,
        prompt: &f.b,
        cron: &f.c,
        name_lens: a,
        prompt_lens: b,
        cron_lens: c,
        send: ignore,
        retry: nothing,
    };
    let listed = SchedulesModel {
        load: PageLoad::Ready,
        schedules: vec![item],
        agents: vec!["scout".to_owned()],
        ..SchedulesModel::default()
    };
    let form = SchedulesModel {
        form_open: true,
        ..listed.clone()
    };
    let down = SchedulesModel {
        load: PageLoad::Failed {
            cause: "down".to_owned(),
        },
        ..SchedulesModel::default()
    };
    col()
        .child(crate::runs::schedules(
            t,
            &listed,
            &fields,
            SizeClass::Compact,
        ))
        .child(crate::runs::schedules(
            t,
            &form,
            &fields,
            SizeClass::Compact,
        ))
        .child(crate::runs::schedules(
            t,
            &down,
            &fields,
            SizeClass::Compact,
        ))
}

fn failed_shell() -> PhoneShell {
    let mut shell = PhoneShell::default();
    let held = ApprovalsSnapshot {
        phase: FeaturePhase::Content,
        pending: Vec::new(),
        decided: Vec::new(),
        deciding: Vec::new(),
        opened: None,
        decision_fault: Some(DecisionFault {
            call_id: CallId::new(CALL),
            fault: FeatureFault::Protocol { status: Some(500) },
        }),
        refreshed_at: None,
    };
    receive(&mut shell, held, SystemTime::UNIX_EPOCH);
    shell
}

fn names(drawn: &[(String, String)], control: &str) -> bool {
    let (parent, key) = control.rsplit_once('/').unwrap_or(("", control));
    drawn.iter().any(|(k, path)| {
        let keyed = if key.ends_with('-') {
            IDS.iter().any(|id| *k == format!("{key}{id}"))
        } else {
            k == key
        };
        keyed && (parent.is_empty() || path.contains(parent))
    })
}

#[test]
fn every_touch_row_names_a_control_the_phone_views_draw() {
    install(UiTheme::embedded(Embedded::Systemprompt));
    let mut drawn = keys(Fields::default(), approvals);
    drawn.extend(keys(failed_shell(), cards));
    drawn.extend(keys(Fields::default(), runs));
    let missing: Vec<&str> = touch_reaches()
        .iter()
        .map(|row| row.control)
        .filter(|control| !names(&drawn, control))
        .collect();
    assert!(missing.is_empty(), "no control drawn for {missing:?}");
}

#[test]
fn each_row_names_its_variant() {
    let rows = touch_reaches();
    assert!(rows.iter().all(|r| !r.variant.is_empty()));
    assert!(rows.iter().any(|r| r.variant == "Deny"));
    assert!(rows.iter().any(|r| r.variant == "ConfirmWiden"));
}
