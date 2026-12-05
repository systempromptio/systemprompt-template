//! The first run (no brand default, the brand default, an instance that
//! serves no harness), the question dock, the destinations the instance
//! does not admit and the subagent sessions of the startup list.

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult};
use systemprompt_device::view::AccountStatus;
use systemprompt_engine::run::{CallId, EngineEvent, QuestionId, RunStatus};
use systemprompt_engine::store::{ProjectId, SessionId};
use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, DestinationsModel, ExtensionDestination, NotAdmittedReason,
};
use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_models::session::run::{Question, QuestionAsk, QuestionOption};
use systemprompt_models::session::{DiffSummary, JsonMap, Session};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::docks::{DockIntent, DockRequest, option_ref};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::signin::{SignInIntent, SignInProblem, SignInStage};
use systemprompt_ui_views::transcript::RowRef;

use super::super::effect::{Listed, Loaded};
use super::super::{Effect, Event, LiveApp, gate, intents};
use super::{account, app, probed, session, signed_in};

fn submitted(app: &mut LiveApp) -> Vec<Effect> {
    gate::apply(app, SignInIntent::Begin);
    gate::apply(app, SignInIntent::SubmitAddress);
    app.take_effects()
}

#[test]
fn an_empty_field_takes_the_brand_default_and_without_one_asks() {
    let mut branded = app(AccountsSnapshot::default());
    let effects = submitted(&mut branded);
    assert!(matches!(&effects[..], [Effect::Probe(url)] if url == "https://systemprompt.io"));
    let mut plain = app(AccountsSnapshot::default());
    plain.default_instance = None;
    assert!(submitted(&mut plain).is_empty());
    assert!(matches!(
        plain.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::Instance {
            problem: Some(_),
            ..
        })
    ));
}

#[test]
fn an_instance_that_serves_no_harness_is_named_before_any_credential() {
    let mut app = app(AccountsSnapshot::default());
    app.address = TextEdit::new("acme.example");
    submitted(&mut app);
    let withheld = DestinationsModel::from_fn(|_| {
        DestinationAdmission::NotAdmitted(NotAdmittedReason::HostWithheld)
    });
    app.on(Event::Probed {
        address: "https://acme.example".to_owned(),
        result: ProbeResult::Instance(probed("https://acme.example")),
        offer: withheld,
        clients: DiscoveryClients::default(),
    });
    let stage = app.gate.as_ref().map(|g| g.stage.clone());
    assert_eq!(
        stage,
        Some(SignInStage::Problem(SignInProblem::NoHarnessHost))
    );
    gate::apply(&mut app, SignInIntent::OpenBrowser);
    assert!(app.take_effects().is_empty());
    gate::apply(&mut app, SignInIntent::Retry);
    assert!(matches!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::Instance {
            checking: false,
            ..
        })
    ));
}

fn asked(id: &SessionId, multiple: bool) -> QuestionAsk {
    let option = |label: &str| QuestionOption {
        label: label.to_owned(),
        description: String::new(),
    };
    QuestionAsk {
        id: QuestionId::parse(&format!("qst_{:026x}", 9)).unwrap_or_else(|e| panic!("{e}")),
        session: id.clone(),
        call_id: CallId::try_new("call_q".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        questions: vec![Question {
            question: "Which branch?".to_owned(),
            header: String::new(),
            options: vec![option("main"), option("next")],
            multiple,
            free_text: true,
        }],
    }
}

fn with_question(multiple: bool) -> LiveApp {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::SelectSession(session(4)));
    app.take_effects();
    let loaded = Loaded {
        session: None,
        messages: Vec::new(),
        permissions: Vec::new(),
        questions: vec![asked(&session(4), multiple)],
        status: RunStatus::Busy,
    };
    app.on(Event::Loaded {
        id: session(4),
        result: Ok(loaded),
    });
    app.take_effects();
    app
}

#[test]
fn a_single_choice_answers_at_once_and_leaves_the_dock_once_taken() {
    let mut app = with_question(false);
    assert!(matches!(app.dock.head(), Some(DockRequest::Question(q)) if q.free_text));
    intents::dock(&mut app, DockIntent::ToggleOption(option_ref("call_q", 1)));
    intents::dock(&mut app, DockIntent::Answer(RowRef("call_q".to_owned())));
    let effects = app.take_effects();
    let answers = Some(vec![vec!["next".to_owned()]]);
    assert!(
        matches!(&effects[..], [Effect::Answer { call, answers: a, .. }] if call == "call_q" && *a == answers)
    );
    app.on(Event::Answered {
        call: "call_q".to_owned(),
        accepted: true,
    });
    assert!(app.dock.head().is_none());
}

#[test]
fn several_choices_and_own_words_go_together() {
    let mut app = with_question(true);
    intents::dock(&mut app, DockIntent::ToggleOption(option_ref("call_q", 0)));
    intents::dock(&mut app, DockIntent::ToggleOption(option_ref("call_q", 1)));
    *app.dock.text_mut("call_q") = TextEdit::new("and a hotfix");
    intents::dock(&mut app, DockIntent::Answer(RowRef("call_q".to_owned())));
    let all = vec![vec![
        "main".to_owned(),
        "next".to_owned(),
        "and a hotfix".to_owned(),
    ]];
    assert!(
        matches!(&app.take_effects()[..], [Effect::Answer { answers: Some(a), .. }] if *a == all)
    );
}

#[test]
fn a_dismissed_question_tells_the_engine_and_a_lapsed_one_says_why() {
    let mut app = with_question(false);
    intents::dock(&mut app, DockIntent::Dismiss(RowRef("call_q".to_owned())));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Answer { answers: None, .. }]
    ));
    app.on(Event::Answered {
        call: "call_q".to_owned(),
        accepted: false,
    });
    assert!(matches!(app.dock.head(), Some(DockRequest::Question(q)) if !q.phase.in_flight()));
}

#[test]
fn a_question_answered_elsewhere_leaves_the_dock() {
    let mut app = with_question(false);
    let id = asked(&session(4), false).id;
    app.on(Event::Engine(vec![EngineEvent::QuestionResolved {
        id,
        session: session(4),
        answered: true,
    }]));
    assert!(app.dock.head().is_none());
}

#[test]
fn only_destinations_the_instance_does_not_admit_are_listed_disabled() {
    let mut app = signed_in();
    // Why: Scheduled and Settings are listed for a signed-in person and work.
    // Why: the Members and Messages destinations are listed whatever the
    // instance admits; the rule under test is the extension destinations'.
    let ids = |app: &LiveApp| -> Vec<String> {
        app.destinations()
            .into_iter()
            .map(|d| d.id)
            .filter(|id| id != "messages" && id != "members")
            .collect()
    };
    assert_eq!(ids(&app), ["scheduled", "settings"]);
    app.on(Event::Enabled(Some(vec!["drive".to_owned()])));
    let listed: Vec<_> = app
        .destinations()
        .into_iter()
        .filter(|d| d.id != "messages" && d.id != "members")
        .collect();
    assert_eq!(
        ids(&app),
        [
            "brain",
            "governance",
            "drive",
            "scheduled",
            "notifications",
            "settings"
        ]
    );
    let working = |id: &str| matches!(id, "drive" | "scheduled" | "settings");
    assert!(
        listed
            .iter()
            .all(|d| d.unavailable.is_some() != working(&d.id))
    );
    app.on(Event::Enabled(None));
    let drive = DestinationsModel::from_fn(|d| match d {
        ExtensionDestination::Drive => {
            DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted)
        },
        ExtensionDestination::Brain | ExtensionDestination::Governance => {
            DestinationAdmission::Unstated
        },
    });
    app.on(Event::Discovered(drive));
    assert_eq!(ids(&app), ["drive", "scheduled", "settings"]);
    app.on(Event::Accounts(account(AccountStatus::SignedOut)));
    assert!(app.destinations().is_empty());
}

fn row(n: u64, parent: Option<SessionId>) -> Session {
    Session {
        id: session(n),
        project_id: ProjectId::parse(&format!("prj_{:026x}", 1)).unwrap_or_else(|e| panic!("{e}")),
        parent_id: parent,
        directory: "/work/acme".into(),
        title: format!("Session {n}"),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: 1,
        updated_at: 1,
        archived_at: None,
    }
}

#[test]
fn the_startup_list_holds_each_parents_subagent_sessions() {
    let mut app = signed_in();
    let listed = Listed {
        roots: vec![row(5, None)],
        children: vec![row(6, Some(session(5)))],
    };
    app.on(Event::Sessions(Ok(listed)));
    assert_eq!(app.sessions.children(&session(5)).len(), 1);
    assert!(app.sessions.contains(&session(6)));
}
