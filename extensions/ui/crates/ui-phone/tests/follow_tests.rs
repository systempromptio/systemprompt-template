// What core added under the phone at e1f6bb82f0: the rule holding a call on
// its card, the decider's name on a decision, the build and core release in
// About, a managed key mismatch read as a failed sync, and the key review in
// the desktop's words with fingerprints grouped in fours.

use chrono::TimeDelta;
use systemprompt_harness::client::approvals::{DecidedApproval, Recording};
use systemprompt_harness::client::preferences::{Settings, ThemeChoice};
use systemprompt_identifiers::{AgentName, CallId, ContextId};
use systemprompt_mobile::{
    Appearance, AppearanceSource, ApprovalsSnapshot, FeaturePhase, InstanceFacts, KeyTrust,
    PreferencesSnapshot, SessionSnapshot, SupportFacts, SyncState, SyncStop, VersionFloors,
};
use systemprompt_models::sessions::{
    ApprovalOutcome, ApprovalSession, ApprovalView, ExecutionMode, SessionProvenance,
};
use systemprompt_ui_phone::bind::{apply, preferences, queue};
use systemprompt_ui_phone::components::locale::Locale;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::model::{ListPhase, SignInStage};
use systemprompt_ui_phone::{Intent, Screen};
use systemprompt_ui_views::settings::SettingsSection;

use crate::support::{
    COMPACT, approval, find, has, now, phone, run, signed_in, tap, with_approvals, words,
};

fn view(call: &CallId, rule: Option<&str>) -> ApprovalView {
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
        tool: "edit".to_owned(),
        summary: "Edit src/lib.rs".to_owned(),
        input_hash: "sha256:0f1e".to_owned(),
        widening: None,
        rule: rule.map(str::to_owned),
        requested_at: now() - TimeDelta::minutes(5),
        expires_at: now() + TimeDelta::minutes(25),
    }
}

#[test]
fn the_rule_and_the_deciders_name_reach_the_model() {
    let held = CallId::try_new("call-1").expect("a call id");
    let done = CallId::try_new("call-2").expect("a call id");
    let snapshot = ApprovalsSnapshot {
        phase: FeaturePhase::Waiting,
        pending: vec![view(&held, Some("edit src/**"))],
        decided: vec![DecidedApproval {
            call_id: done.clone(),
            view: Some(view(&done, None)),
            recording: Recording::Recorded,
            outcome: ApprovalOutcome::Allowed,
            decided_by: None,
            decided_by_name: Some("Ada Lovelace".to_owned()),
            decided_at: now(),
        }],
        deciding: Vec::new(),
        opened: None,
        decision_fault: None,
        refreshed_at: None,
    };
    let model = queue(Locale::En, &snapshot, now());
    assert_eq!(model.waiting[0].rule.as_deref(), Some("edit src/**"));
    assert_eq!(model.recent[0].by.as_deref(), Some("Ada Lovelace"));
}

#[test]
fn the_card_says_which_rule_holds_the_call() {
    let (mut state, _) = signed_in(COMPACT);
    let mut held = approval("a1", 5);
    held.rule = Some("edit src/**".to_owned());
    with_approvals(&mut state, vec![held]);
    state.routes.reset(Screen::Approvals);
    state.routes.push(Screen::Approval(CallId::new("a1")));
    let rt = run(state, COMPACT, false);
    assert_eq!(
        find(&rt, "request-rule").text.as_deref(),
        Some("Held by edit src/**")
    );
}

#[test]
fn about_carries_the_build_and_the_core_release() {
    let snapshot = PreferencesSnapshot {
        phase: FeaturePhase::Waiting,
        settings: Settings {
            theme: ThemeChoice::System,
            notifications: true,
        },
        support: SupportFacts {
            build: "1.4.0 (212)".to_owned(),
            core_version: "0.87.0".to_owned(),
            harness_version: "0.87.0".to_owned(),
            instance: "acme.example".to_owned(),
            admitted: Vec::new(),
        },
        save_failed: false,
        signing_out: false,
    };
    let model = preferences(Locale::En, &snapshot);
    assert_eq!(model.build, "1.4.0 (212)");
    assert_eq!(model.core_version, "0.87.0");
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Preferences);
    state.routes.push(Screen::Setting(SettingsSection::About));
    state.preferences = model;
    state.preferences.phase = ListPhase::Content;
    let rt = run(state, COMPACT, false);
    assert_eq!(
        find(&rt, "fact-build").label.as_deref(),
        Some("Build: 1.4.0 (212)")
    );
    assert_eq!(
        find(&rt, "fact-core").label.as_deref(),
        Some("Core: 0.87.0")
    );
}

fn session(trust: KeyTrust, sync: SyncState) -> SessionSnapshot {
    SessionSnapshot {
        phase: FeaturePhase::Waiting,
        instance: InstanceFacts {
            address: "https://acme.example".to_owned(),
            display_name: Some("Acme".to_owned()),
            sign_in_hint: None,
            attachments: None,
            floors: VersionFloors {
                ios: None,
                android: None,
            },
        },
        user: None,
        trust,
        sync,
        features: None,
        signed_out: None,
        appearance: Appearance {
            source: AppearanceSource::Discovery,
            display_name: Some("Acme".to_owned()),
            sign_in_hint: None,
            logo_url: None,
            theme_css_url: None,
            docs_url: None,
            contact_email: None,
            theme: None,
            theme_mode: None,
        },
    }
}

#[test]
fn a_managed_key_mismatch_is_a_failed_sync_not_a_key_to_trust() {
    let (mut state, _) = phone(COMPACT);
    apply(
        &mut state,
        Update::Session(session(
            KeyTrust::Changed {
                pinned: "SHA256:ab12".to_owned(),
                offered: "SHA256:cd34".to_owned(),
            },
            SyncState::Stopped {
                stop: SyncStop::ManagedKeyMismatch,
            },
        )),
    );
    assert!(
        matches!(state.signin, SignInStage::SyncFailed { .. }),
        "{:?}",
        state.signin
    );
    apply(
        &mut state,
        Update::Session(session(
            KeyTrust::Changed {
                pinned: "SHA256:ab12".to_owned(),
                offered: "SHA256:cd34".to_owned(),
            },
            SyncState::Stopped {
                stop: SyncStop::KeyChanged,
            },
        )),
    );
    assert!(matches!(state.signin, SignInStage::Trust { .. }));
}

#[test]
fn a_first_key_is_trusted_or_cancelled_in_fours() {
    let (mut state, _) = phone(COMPACT);
    state.instance = Some("Acme".to_owned());
    state.signin = SignInStage::Trust {
        offered: "SHA256:ab12cd34ef56".to_owned(),
        pinned: None,
    };
    let mut rt = run(state, COMPACT, false);
    assert!(words(&rt).contains("Trust this instance"));
    assert_eq!(
        find(&rt, "fingerprint").label.as_deref(),
        Some("Offered key: SHA256 ab12 cd34 ef56")
    );
    assert!(has(&rt, "cancel-key") && !has(&rt, "fingerprint-pinned"));
    tap(&mut rt, "cancel-key");
    assert_eq!(rt.state.sent, vec![Intent::SignOut]);
}

#[test]
fn a_changed_key_says_what_it_can_mean() {
    let (mut state, _) = phone(COMPACT);
    state.signin = SignInStage::Trust {
        offered: "SHA256:cd34ef56".to_owned(),
        pinned: Some("SHA256:ab12".to_owned()),
    };
    let mut rt = run(state, COMPACT, false);
    let said = words(&rt);
    assert!(said.contains("reinstalled or that something is intercepting it"));
    assert!(said.contains("Trust the new key") && said.contains("Sign out"));
    assert_eq!(
        find(&rt, "fingerprint-pinned").label.as_deref(),
        Some("Trusted key: SHA256 ab12")
    );
    tap(&mut rt, "trust");
    assert_eq!(rt.state.sent, vec![Intent::TrustKey]);
}
