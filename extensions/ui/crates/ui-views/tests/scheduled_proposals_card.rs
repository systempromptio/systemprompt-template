// The routine proposal card at every size, brand and scheme for every kind:
// a change drawn field by field as before and after, the warnings and the
// credentials still missing; Accept, Edit first and Reject with a reason
// each handing the host its intent; the failure kept with the actions; the
// settled record; the words in each language; the palette entries.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::scheduled::proposals::{
    ProposalChange, ProposalField, ProposalFields, ProposalKind, ProposalStage, ProposalValue,
    ProposalWarning, RoutineProposal, RoutineProposalIntent, routine_proposal_bindings_in,
    routine_proposal_card,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, REGULAR, assert_labelled, assert_still, find, has, matrix, run, sizes, tokens,
};

const KINDS: [ProposalKind; 5] = [
    ProposalKind::Create,
    ProposalKind::Update,
    ProposalKind::Delete,
    ProposalKind::Run,
    ProposalKind::Settings,
];

fn proposal(kind: ProposalKind, stage: ProposalStage, locale: Locale) -> RoutineProposal {
    let before = (kind == ProposalKind::Update)
        .then(|| ProposalValue::Text("Every day at 09:00".to_owned()));
    RoutineProposal {
        id: RowRef("p1".to_owned()),
        kind,
        name: "Morning digest".to_owned(),
        changes: vec![
            ProposalChange {
                field: ProposalField::Schedule,
                value: ProposalValue::Text("Weekdays at 08:00".to_owned()),
                before,
            },
            ProposalChange {
                field: ProposalField::Background,
                value: ProposalValue::Switch(true),
                before: None,
            },
        ],
        instructions: Some("Summarise the open issues.".to_owned()),
        warnings: vec![ProposalWarning::Bypass],
        missing: vec!["GITHUB_TOKEN".to_owned()],
        input: "{\"name\":\"Morning digest\"}".to_owned(),
        input_open: true,
        stage,
        locale,
    }
}

struct CardApp {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    card: RoutineProposal,
    name: TextEdit,
    instructions: TextEdit,
    reason: TextEdit,
    sent: Vec<RoutineProposalIntent>,
}

impl CardApp {
    fn new(brand: Embedded, dark: bool, size: SizeClass, card: RoutineProposal) -> Self {
        Self {
            brand,
            dark,
            size,
            card,
            name: TextEdit::default(),
            instructions: TextEdit::default(),
            reason: TextEdit::default(),
            sent: Vec::new(),
        }
    }
}

fn send(app: &mut CardApp, intent: RoutineProposalIntent) {
    app.sent.push(intent);
}

fn name_lens(app: &mut CardApp) -> &mut TextEdit {
    &mut app.name
}

fn instructions_lens(app: &mut CardApp) -> &mut TextEdit {
    &mut app.instructions
}

fn reason_lens(app: &mut CardApp) -> &mut TextEdit {
    &mut app.reason
}

fn view(app: &CardApp, _: &mut Cx<CardApp>) -> El {
    let fields = ProposalFields {
        name: &app.name,
        instructions: &app.instructions,
        reason: &app.reason,
        name_lens,
        instructions_lens,
        reason_lens,
        send,
    };
    routine_proposal_card(tokens(app.brand, app.dark), &app.card, &fields, app.size)
}

fn tap<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    Run::tap(rt, key);
    rt.frame(0.0);
}

fn p1() -> RowRef {
    RowRef("p1".to_owned())
}

#[test]
fn scheduled_proposals_every_kind_and_stage_draws_at_every_size_brand_and_scheme() {
    let stages = [
        ProposalStage::Asking,
        ProposalStage::Editing,
        ProposalStage::Rejecting,
        ProposalStage::Sending,
        ProposalStage::Failed {
            cause: "The instance refused it".to_owned(),
        },
        ProposalStage::Accepted,
        ProposalStage::Rejected {
            reason: Some("Not on Fridays".to_owned()),
        },
    ];
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for kind in KINDS {
                for stage in stages.clone() {
                    let app =
                        CardApp::new(brand, dark, size, proposal(kind, stage.clone(), Locale::En));
                    let rt = run(app, view, window, dark);
                    assert_still(&rt);
                    assert_labelled(&rt);
                    assert!(has(&rt, "routine-proposal-p1"));
                    assert!(has(&rt, "routine-proposal-diff"));
                    match stage {
                        ProposalStage::Accepted | ProposalStage::Rejected { .. } => {
                            assert!(
                                has(&rt, "routine-proposal-settled")
                                    && !has(&rt, "routine-proposal-accept")
                            );
                        },
                        ProposalStage::Failed { .. } => {
                            assert!(
                                has(&rt, "routine-proposal-failed")
                                    && has(&rt, "routine-proposal-accept")
                            );
                        },
                        ProposalStage::Rejecting => {
                            assert!(has(&rt, "routine-proposal-reason-field"));
                        },
                        ProposalStage::Editing => assert!(has(&rt, "routine-proposal-edit-stage")),
                        ProposalStage::Asking | ProposalStage::Sending => {
                            assert_eq!(has(&rt, "routine-proposal-edit"), kind.editable());
                        },
                        ProposalStage::CloudWaiting | ProposalStage::CloudUnavailable => {},
                    }
                }
            }
        }
    }
}

#[test]
fn scheduled_proposals_an_update_reads_each_change_as_before_and_after() {
    let app = CardApp::new(
        BRAND,
        false,
        SizeClass::Regular,
        proposal(ProposalKind::Update, ProposalStage::Asking, Locale::En),
    );
    let rt = run(app, view, REGULAR, false);
    assert_eq!(
        find(&rt, "routine-proposal-field-0").label.as_deref(),
        Some("Schedule: Every day at 09:00 to Weekdays at 08:00")
    );
    assert_eq!(
        find(&rt, "routine-proposal-field-1").label.as_deref(),
        Some("Keep running tasks with the app closed: On")
    );
    assert!(has(&rt, "routine-proposal-warning-0"));
    assert!(has(&rt, "routine-proposal-missing"));
    assert!(has(&rt, "routine-proposal-input-body"));
}

#[test]
fn scheduled_proposals_accept_edit_and_reject_hand_the_host_their_intent() {
    let app = CardApp::new(
        BRAND,
        false,
        SizeClass::Regular,
        proposal(ProposalKind::Create, ProposalStage::Asking, Locale::En),
    );
    let mut rt = run(app, view, REGULAR, false);
    tap(&mut rt, "routine-proposal-accept");
    tap(&mut rt, "routine-proposal-edit");
    tap(&mut rt, "routine-proposal-reason");
    tap(&mut rt, "routine-proposal-reject");
    tap(&mut rt, "routine-proposal-credentials");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![
                RoutineProposalIntent::Accept(p1()),
                RoutineProposalIntent::Edit(p1()),
                RoutineProposalIntent::OpenReject(p1()),
                RoutineProposalIntent::reject(p1()),
                RoutineProposalIntent::OpenCredentials(p1()),
            ]
        );
    });
}

#[test]
fn scheduled_proposals_a_reason_travels_with_the_reject() {
    let app = CardApp::new(
        BRAND,
        false,
        SizeClass::Regular,
        proposal(ProposalKind::Create, ProposalStage::Rejecting, Locale::En),
    );
    let mut rt = run(app, view, REGULAR, false);
    rt.update(|app, _| app.reason = TextEdit::new("Not on Fridays"));
    rt.frame(0.0);
    tap(&mut rt, "routine-proposal-reason-send");
    rt.update(|app, _| {
        assert_eq!(
            app.sent,
            vec![RoutineProposalIntent::Reject {
                row: p1(),
                reason: Some("Not on Fridays".to_owned())
            }]
        );
    });
}

#[test]
fn scheduled_proposals_the_card_speaks_each_language() {
    let want = [
        (Locale::En, "The agent wants to create a task"),
        (Locale::Es, "El agente quiere crear una tarea"),
        (Locale::Fr, "L'agent veut créer une tâche"),
        (Locale::Nl, "De agent wil een taak maken"),
    ];
    for (locale, title) in want {
        let app = CardApp::new(
            BRAND,
            false,
            SizeClass::Regular,
            proposal(ProposalKind::Create, ProposalStage::Asking, locale),
        );
        let rt = run(app, view, REGULAR, false);
        assert_eq!(
            find(&rt, "routine-proposal-p1").label.as_deref(),
            Some(title)
        );
        assert_eq!(routine_proposal_bindings_in(locale).len(), 8);
    }
}
