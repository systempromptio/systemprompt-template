//! The live tour's scenes over a reading made by hand: each reaches the
//! state it names, the sign-in needs no account, a reading that needs a
//! sign-in stops the signed-in scenes, a refused Brain and a Governance
//! page with no session reach their states, and every scene holds to the native
//! bar in the brand's cells.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::protocol::ids::AccountId;
use systemprompt_device::view::{AccountStatus, AccountView};
use systemprompt_engine::store::{ProjectId, SessionId};
use systemprompt_harness::client::screen::brain::Availability;
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_models::session::run::ModelSpec;
use systemprompt_models::session::{DiffSummary, JsonMap, Session};
use systemprompt_ui_desktop::live::LiveApp;
use systemprompt_ui_desktop::live::destinations::brain;
use systemprompt_ui_desktop::live::effect::Listed;
use systemprompt_ui_tour::cell::{Motion, SizeClass};
use systemprompt_ui_views::components::theme::Embedded;

use super::{Observed, SCENES, cells, hold_scenes};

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

pub(super) fn session(n: u64) -> SessionId {
    SessionId::parse(&format!("ses_{n:026x}")).unwrap_or_else(|e| panic!("{e}"))
}

pub(super) fn row(n: u64) -> Session {
    Session {
        id: session(n),
        project_id: ProjectId::parse(&format!("prj_{:026x}", 1)).unwrap_or_else(|e| panic!("{e}")),
        parent_id: None,
        directory: "/work/acme/project".into(),
        title: format!("Session {n}"),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: 1,
        updated_at: 10,
        archived_at: None,
    }
}

pub(super) fn model() -> ModelSpec {
    serde_json::from_value(serde_json::json!({
        "id": "sonnet",
        "name": "Claude Sonnet",
        "protocol": "messages",
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn reading(accounts: AccountsSnapshot) -> Observed {
    Observed {
        accounts,
        default_instance: Some("https://systemprompt.io".to_owned()),
        project: "/work/acme/project".into(),
        sync: None,
        enabled: Some(ADMITTED.iter().map(|id| (*id).to_owned()).collect()),
        offer: DestinationsModel::unstated(),
        listed: Listed {
            roots: vec![row(1), row(2)],
            children: Vec::new(),
        },
        models: vec![model()],
        session: row(1),
    }
}

const ADMITTED: [&str; 4] = ["notifications", "brain", "governance", "drive"];

fn signed_in() -> Observed {
    reading(account(AccountStatus::SignedIn))
}

#[test]
fn every_scene_reaches_the_state_it_names() {
    let observed = signed_in();
    for scene in SCENES {
        if let Err(cause) = (scene.build)(&observed) {
            panic!("{}: {cause}", scene.name);
        }
    }
}

#[test]
fn the_sign_in_needs_no_account_and_the_rest_need_one() {
    let observed = reading(AccountsSnapshot::default());
    for scene in SCENES {
        let built = (scene.build)(&observed);
        assert_eq!(built.is_ok(), scene.name == "sign-in", "{}", scene.name);
    }
}

#[test]
fn a_destination_the_instance_does_not_admit_stops_its_scene() {
    let mut observed = signed_in();
    observed.enabled = Some(Vec::new());
    for name in [
        "notifications",
        "brain",
        "governance",
        "drive",
        "brain off",
        "governance without a session",
    ] {
        let scene = SCENES
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("no {name} scene"));
        assert!((scene.build)(&observed).is_err(), "{name}");
    }
}

#[test]
fn every_page_has_a_scene() {
    for name in [
        "home",
        "settings",
        "notifications",
        "brain",
        "governance",
        "drive",
    ] {
        assert!(SCENES.iter().any(|s| s.name == name), "{name}");
    }
}

fn scene(observed: &Observed, name: &str) -> LiveApp {
    let scene = SCENES
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no {name} scene"));
    (scene.build)(observed).unwrap_or_else(|cause| panic!("{name}: {cause}"))
}

#[test]
fn the_brain_off_scene_shows_the_pane_with_the_brain_refused() {
    let app = scene(&signed_in(), "brain off");
    assert!(brain::is_open(&app));
    assert_eq!(app.brain.availability(true), Availability::Disabled);
}

#[test]
fn the_governance_scene_without_a_session_has_none_open() {
    let app = scene(&signed_in(), "governance without a session");
    assert!(app.current().is_none());
    assert!(app.governance.session.is_none());
}

#[test]
fn the_cells_are_the_brands_regular_window_in_both_schemes_and_motions() {
    let all = cells(Embedded::Graphite);
    assert_eq!(all.len(), 4);
    assert!(
        all.iter()
            .all(|c| c.brand == Embedded::Graphite && c.size == SizeClass::Regular)
    );
    assert_eq!(all.iter().filter(|c| c.dark).count(), 2);
    assert_eq!(
        all.iter().filter(|c| c.motion == Motion::Reduced).count(),
        2
    );
}

#[test]
fn every_scene_keeps_the_native_rules() {
    let broken = hold_scenes(&signed_in(), Embedded::Systemprompt, SCENES);
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
