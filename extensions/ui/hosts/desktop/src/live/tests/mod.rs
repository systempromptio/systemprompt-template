//! The live reducer without a window or a runtime: the sign-in gate, a
//! send from the home page, a status change, an approval answered from the
//! dock, the model picker and what the window saves. `asks` covers the
//! first run, the question dock, the destinations and the subagent list;
//! `links` the links into the window and a failed session list; `stream`
//! a reply as it streams in; `project` the window with no folder chosen;
//! `window` the live view held to the native bar's tree rules; `tabs` the
//! open sessions and the page; `columns` the three columns (the pane
//! beside the conversation, the side toggles, the fit); `drafts` the
//! per-session drafts; `session_menu` compact, delete with confirmation and
//! copying a message; `settings` the Settings destination; `rules` its
//! permission rules; `settings_servers` and `settings_agents` its MCP servers
//! and its agents and skills; `sync_wait` a first sync that does not land;
//! `details` the session's details in the pane; `work_pane`, `work_proposals`
//! and `work_artifacts` the working pane's binding, a document's proposals and
//! the session's artifacts; `account_menu` the sidebar foot's account menu;
//! `toasts` the window's toasts; `key_trust` the manifest signing key's review;
//! `edits` a session's changed files, revert and rename; `motion` the
//! reduced-motion override; `publishing` a local session's record on the
//! instance; `slot` the composer's place given to a held request or a failed
//! send; `layout` the reading preferences; `zoom` the window's zoom and `look`
//! the follow-up, reduce motion and the withheld font size; `gate_update`
//! an instance that serves no desktop app and a build below its floor;
//! `update_machine`, `update_intents`, `update_marker`, `whats_new` and
//! `update_e2e` the desktop update.

mod account;
mod account_menu;
mod accounts_instances;
mod accounts_notices;
mod accounts_people;
mod accounts_resume;
mod accounts_sync;
mod appearance;
mod approvals_drawn;
mod artifact_edits;
mod asks;
mod brain;
mod brain_instance;
mod brain_reads;
mod closed_tabs;
mod columns;
mod composer;
mod composer_motion;
mod details;
mod discovery_retry;
mod docks;
mod drafts;
mod drive;
mod drive_actions;
mod drive_anchor;
mod drive_browse;
mod drive_browse_firsts;
mod drive_browse_section;
mod drive_browse_verbs;
mod drive_desks;
mod drive_desks_slots;
mod drive_edit;
mod drive_edit_generation;
mod drive_edit_leave;
mod drive_join;
mod drive_join_modes;
mod drive_join_share;
mod drive_marks;
mod drive_menus;
mod drive_open_section;
mod drive_panes;
mod drive_parts;
mod drive_port;
mod drive_reply_held;
mod drive_reread;
mod drive_save;
mod drive_share_refused;
mod drive_sheet_rename;
mod drive_tab_drag;
mod drive_thumbs_host;
mod drive_tree;
mod drive_two_windows;
mod edits;
mod effort;
mod empty_session;
mod fake_chats;

mod gate_cover;
mod gate_update;
mod governance;
mod governance_instance;
mod header_round;
mod history;
mod inbox;
mod inline_artifacts;
mod instance_down;
mod kept_actions;
mod kept_artifacts;
mod kept_host;
mod kept_reads;
mod kept_wire;
mod key_trust;
mod knowledge;
mod layers;
mod layout;
mod links;
mod locale;
mod look;
mod members_messages;
mod members_messages_read;
mod members_messages_refs;
mod members_messages_slack;
mod members_people;
mod members_people_edges;
mod menubar;
mod motion;
mod narrow_window;
mod navigation_commands;
mod notice_leads;
mod notifications;
mod palette;
mod pane_drawn;
mod patches;
mod person_drive;
mod pickers;
mod plans;
mod plans_host;
mod platform_requests;
mod prefs;
mod project;
mod projects;
mod proposals_settled;
mod publishing;
mod register_search;
mod remote;
mod remote_pairing;
mod retry_reply;
mod rollout_inputs;
mod rules;
mod runner_live;
mod scheduled_adopt;
mod scheduled_cloud_chat;
mod scheduled_desks;
mod scheduled_form_agents;
mod scheduled_form_options;
mod scheduled_gaps;
mod scheduled_join;
mod scheduled_plans_lane;
mod scheduled_proposals_outcomes;
mod scheduled_runs;
mod scheduled_runs_local;
mod scheduled_runs_news;
mod scheduled_runs_proposals;
mod sections_compact;
mod session_menu;
mod sessions;
mod settings;
mod settings_agents;
mod settings_servers;
mod shell_join;
mod sidebar_foot_host;
mod signin_stages;
mod slot;
mod stream;
mod stream_model;
mod sync_wait;
mod tabs;
mod toasts;
mod update_e2e;
mod update_intents;
mod update_machine;
mod update_marker;
mod whats_new;
mod window;
mod work_artifact_keys;
mod work_artifacts;
mod work_pane;
mod work_proposals;
mod work_receipts;
mod work_review;
mod zoom;

use systemprompt_device::accounts::{AccountsSnapshot, ProbeResult, ProbedInstance};
use systemprompt_device::view::{AccountStatus, AccountView, SignInOutcome};
use systemprompt_engine::run::{
    CallId, EngineEvent, PermissionAsk, PermissionId, Reply, RunStatus,
};
use systemprompt_engine::store::SessionId;
use systemprompt_identifiers::AccountId;
use systemprompt_models::bridge::clients::DiscoveryClients;
use systemprompt_ui_screens::build::destinations::DestinationsModel;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerIntent, SendPhase};
use systemprompt_ui_views::docks::DockIntent;
use systemprompt_ui_views::pickers::{PickerIntent, PickerList};
use systemprompt_ui_views::signin::{AddressProblem, SignInIntent, SignInProblem, SignInStage};
use systemprompt_ui_views::transcript::RowRef;

use super::effect::Loaded;
use super::error::LiveError;
use super::work::WorkEffect;
use super::{Effect, Event, LiveApp, Start, gate, intents};

pub(super) fn failed(cause: &str) -> LiveError {
    LiveError::from(std::io::Error::other(cause.to_owned()))
}

pub(super) fn account(status: AccountStatus) -> AccountsSnapshot {
    let id = AccountId::new("acct-1");
    AccountsSnapshot {
        accounts: vec![AccountView {
            id: id.clone(),
            label: "Acme".to_owned(),
            url: "https://acme.example".to_owned(),
            user: None,
            org: None,
            status,
            active: true,
            fingerprint: None,
            pinned: None,
            trusted: true,
        }],
        active: Some(id),
        ..AccountsSnapshot::default()
    }
}

pub(super) fn app(accounts: AccountsSnapshot) -> LiveApp {
    LiveApp::new(Start {
        accounts,
        project: Some("/work/acme".into()),
        default_instance: Some("https://systemprompt.io".to_owned()),
        ..Start::default()
    })
}

pub(super) fn signed_in() -> LiveApp {
    let mut app = app(account(AccountStatus::SignedIn));
    app.take_effects();
    app
}

pub(super) fn session(n: u64) -> SessionId {
    SessionId::parse(&format!("ses_{n:026x}")).unwrap_or_else(|e| panic!("{e}"))
}

pub(super) fn probed(address: &str) -> ProbedInstance {
    ProbedInstance {
        url: address.to_owned(),
        host: address.trim_start_matches("https://").to_owned(),
        label: "Acme".to_owned(),
        version: None,
        modes: Vec::new(),
        sign_in_hint: None,
    }
}

#[test]
fn a_first_launch_opens_on_the_welcome_with_the_field_empty() {
    let mut app = app(AccountsSnapshot::default());
    assert_eq!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(&SignInStage::Welcome)
    );
    assert_eq!(app.address.text, "");
    assert_eq!(
        app.default_instance.as_deref(),
        Some("https://systemprompt.io")
    );
    assert_eq!(app.take_effects().len(), 0);
}

#[test]
fn a_relaunch_signed_in_skips_the_gate_and_reads_the_project() {
    let mut app = app(account(AccountStatus::SignedIn));
    assert!(app.gate.is_none());
    let effects = app.take_effects();
    assert!(matches!(&effects[0], Effect::ListSessions(dir) if dir.ends_with("acme")));
    assert!(matches!(effects[1], Effect::LoadModels));
}

#[test]
fn signing_in_names_each_failure_and_ends_signed_in() {
    let mut app = app(AccountsSnapshot::default());
    gate::apply(&mut app, SignInIntent::Begin);
    app.default_instance = None;
    app.address = TextEdit::new("  ");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    let empty = SignInStage::Instance {
        checking: false,
        problem: Some(AddressProblem::Empty),
    };
    assert_eq!(app.gate.as_ref().map(|g| g.stage.clone()), Some(empty));
    app.address = TextEdit::new("acme.example");
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    assert!(
        matches!(&app.take_effects()[..], [Effect::Probe(url)] if url == "https://acme.example")
    );
    app.on(Event::Probed {
        address: "https://acme.example".to_owned(),
        result: ProbeResult::Unreachable,
        offer: DestinationsModel::unstated(),
        clients: DiscoveryClients::default(),
    });
    let unreachable = SignInStage::Problem(SignInProblem::Unreachable {
        address: "https://acme.example".to_owned(),
    });
    assert_eq!(
        app.gate.as_ref().map(|g| g.stage.clone()),
        Some(unreachable)
    );
    gate::apply(&mut app, SignInIntent::SubmitAddress);
    app.take_effects();
    let found = probed("https://acme.example");
    app.on(Event::Probed {
        address: found.url.clone(),
        result: ProbeResult::Instance(found),
        offer: DestinationsModel::unstated(),
        clients: DiscoveryClients::default(),
    });
    gate::apply(&mut app, SignInIntent::OpenBrowser);
    assert!(matches!(&app.take_effects()[..], [Effect::SignIn(_)]));
    app.on(Event::SignInEnded(SignInOutcome::Denied));
    assert_eq!(
        app.gate.as_ref().map(|g| g.stage.clone()),
        Some(SignInStage::Problem(SignInProblem::Denied))
    );
    gate::apply(&mut app, SignInIntent::Retry);
    gate::apply(&mut app, SignInIntent::OpenBrowser);
    app.on(Event::SignInEnded(SignInOutcome::SignedIn));
    app.on(Event::Accounts(account(AccountStatus::SignedIn)));
    gate::apply(&mut app, SignInIntent::Continue);
    assert!(app.gate.is_none());
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::ListSessions(_)))
    );
}

#[test]
fn a_refused_credential_closes_the_gate_over_the_window_again() {
    let mut app = signed_in();
    app.on(Event::Accounts(account(AccountStatus::SignedOut)));
    assert!(matches!(
        app.gate.as_ref().map(|g| &g.stage),
        Some(SignInStage::Instance { .. })
    ));
}

#[test]
fn a_send_from_home_starts_a_session_and_follows_its_run() {
    let mut app = signed_in();
    app.composer.draft = TextEdit::new("Explain this project");
    intents::composer(&mut app, ComposerIntent::Send);
    assert_eq!(app.composer.phase, SendPhase::Sending);
    assert!(matches!(&app.take_effects()[..], [Effect::Start { .. }]));
    app.on(Event::Sent {
        id: session(1),
        result: Ok(()),
    });
    assert_eq!(app.composer.draft.text, "");
    assert_eq!(app.composer.phase, SendPhase::Streaming);
    app.open = Some(super::OpenSession::new(session(1)));
    app.on(Event::Engine(vec![EngineEvent::Status {
        session: session(1),
        status: RunStatus::Idle,
    }]));
    assert_eq!(app.composer.phase, SendPhase::Idle);
}

#[test]
fn a_failed_send_keeps_the_draft_and_names_the_cause() {
    let mut app = signed_in();
    app.composer.draft = TextEdit::new("Hello");
    intents::composer(&mut app, ComposerIntent::Send);
    app.on(Event::Started(Err(failed(
        "the instance refused the session",
    ))));
    assert_eq!(app.composer.draft.text, "Hello");
    assert!(
        matches!(&app.composer.phase, SendPhase::Failed { cause } if cause.contains("refused"))
    );
}

fn ask(id: &SessionId) -> PermissionAsk {
    PermissionAsk {
        id: PermissionId::parse(&format!("per_{:026x}", 7)).unwrap_or_else(|e| panic!("{e}")),
        session: id.clone(),
        call_id: CallId::try_new("call_1".to_owned()).unwrap_or_else(|e| panic!("{e}")),
        tool: "read".to_owned(),
        permission: "read".to_owned(),
        patterns: vec![".env".to_owned()],
        always: Vec::new(),
        title: "Read .env".to_owned(),
        metadata: serde_json::Value::Null,
        input: serde_json::Value::Null,
        target: None,
    }
}

#[test]
fn an_approval_waits_in_the_dock_and_its_answer_goes_to_the_engine() {
    let mut app = signed_in();
    intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::SelectSession(session(2)),
    );
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Load(_), Effect::Work(WorkEffect::LoadArtifacts(_))]
    ));
    let loaded = Loaded {
        session: None,
        messages: Vec::new(),
        permissions: vec![ask(&session(2))],
        questions: Vec::new(),
        status: RunStatus::Busy,
    };
    app.on(Event::Loaded {
        id: session(2),
        result: Ok(loaded),
    });
    assert!(app.dock.head().is_some());
    assert!(matches!(&app.take_effects()[..], [Effect::FocusDock]));
    intents::dock(&mut app, DockIntent::Approve(RowRef("call_1".to_owned())));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Reply {
            reply: Reply::Once,
            ..
        }]
    ));
    app.on(Event::Replied {
        call: "call_1".to_owned(),
        accepted: true,
    });
    assert!(app.dock.head().is_none());
    assert_eq!(app.transcript.records.len(), 1);
    assert!(matches!(&app.take_effects()[..], [Effect::FocusInput]));
}

#[test]
fn the_model_picker_lists_the_live_models_and_applies_the_choice() {
    let mut app = signed_in();
    assert_eq!(app.model_list(), PickerList::Loading);
    intents::composer(&mut app, ComposerIntent::PickModel);
    assert!(app.picker.is_open());
    app.on(Event::Models(Vec::new()));
    assert_eq!(app.model_list(), PickerList::Ready(Vec::new()));
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef("claude-sonnet".to_owned())),
    );
    assert_eq!(app.model.as_deref(), Some("claude-sonnet"));
    assert_eq!(app.recent_models, vec!["claude-sonnet".to_owned()]);
}

#[test]
fn the_window_saves_the_open_session_and_reopens_it() {
    let mut app = signed_in();
    intents::frame(
        &mut app,
        systemprompt_ui_views::frame::FrameIntent::SelectSession(session(3)),
    );
    let prefs = app.prefs();
    assert_eq!(
        prefs.window.as_ref().and_then(|w| w.route.clone()),
        Some(session(3).as_str().to_owned())
    );
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs,
        default_instance: None,
        ..Start::default()
    });
    assert_eq!(again.restore, Some(session(3)));
}
