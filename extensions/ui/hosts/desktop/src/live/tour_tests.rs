//! The live tour's scenes over a reading made by hand: each reaches the
//! state it names, the sign-in needs no account, a reading that needs a
//! sign-in stops the signed-in scenes, and every scene holds to the native
//! bar in the brand's cells.

use systemprompt_device::accounts::AccountsSnapshot;
use systemprompt_device::view::AccountStatus;
use systemprompt_engine::run::ModelSpec;
use systemprompt_engine::store::{DiffSummary, JsonMap, ProjectId, Session};
use systemprompt_harness::client::screen::destinations::DestinationsModel;
use systemprompt_ui_tour::cell::{Motion, SizeClass};
use systemprompt_ui_views::components::theme::Embedded;

use super::super::effect::Listed;
use super::super::tests::{account, session};
use super::{Observed, SCENES, cells, hold};

fn row(n: u64) -> Session {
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

fn model() -> ModelSpec {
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
    for name in ["notifications", "brain", "governance", "drive"] {
        let scene = SCENES.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no {name} scene"));
        assert!((scene.build)(&observed).is_err(), "{name}");
    }
}

#[test]
fn every_page_has_a_scene() {
    for name in ["home", "settings", "notifications", "brain", "governance", "drive"] {
        assert!(SCENES.iter().any(|s| s.name == name), "{name}");
    }
}

#[test]
fn the_cells_are_the_brands_regular_window_in_both_schemes_and_motions() {
    let all = cells(Embedded::Graphite);
    assert_eq!(all.len(), 4);
    assert!(all.iter().all(|c| c.brand == Embedded::Graphite && c.size == SizeClass::Regular));
    assert_eq!(all.iter().filter(|c| c.dark).count(), 2);
    assert_eq!(all.iter().filter(|c| c.motion == Motion::Reduced).count(), 2);
}

#[test]
fn every_scene_keeps_the_native_rules() {
    let broken = hold(&signed_in(), Embedded::Systemprompt);
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}
