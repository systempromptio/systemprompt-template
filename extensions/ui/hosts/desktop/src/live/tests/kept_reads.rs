//! Reads with no approval: a pressed Refresh calls first and approves only
//! when core answers `approval_required`; a refresh on its own never approves
//! and leaves the row stale; a listing opens a stale, allowed document bound
//! with refresh `on_open` once on its own, and one that is fresh, manual,
//! unconsented or unbound not at all.

use serde_json::json;
use systemprompt_artifact_wire::{self as wire, Binding, KeptArtifact, Refresh};
use systemprompt_models::documents::live_pages::{
    ConsentState, LivePageCode, LivePageManifestView, LivePagePermissions,
};
use systemprompt_ui_sections::artifact::{Freshness, LiveRefusal};
use systemprompt_ui_sections::row::RowRef;

use super::super::artifact::kept::auto::due;
use super::super::artifact::kept::broker::Refusal;
use super::super::artifact::kept::listing::Found;
use super::super::artifact::kept::live::{LiveJob, LiveOutcome, LiveStep, run};
use super::super::artifact::kept::record::KeptBook;
use super::super::artifact::kept::{KeptEffect, KeptFx, KeptHeard, doc_row, on_event};
use super::super::{Effect, LiveApp};
use super::kept_artifacts::{Fake, binding, block_on};
use super::session;
use super::work_pane::open_session;

const DOC: &str = "doc-9";
const MINUTE: i64 = 60_000;

fn aged(max_age: Option<u32>) -> Binding {
    let mut b = binding();
    b.freshness.max_age_seconds = max_age;
    b.freshness.refresh = Refresh::OnOpen;
    b
}

fn island(b: Option<Binding>) -> KeptArtifact {
    KeptArtifact {
        binding: b,
        ..KeptArtifact::new(
            "Deals",
            wire::Body::Text {
                markdown: "old".to_owned(),
            },
        )
    }
}

fn step(fake: &Fake, step: LiveStep) -> LiveOutcome {
    let job = LiveJob {
        row: RowRef("art-1".to_owned()),
        document: DOC.to_owned(),
        context: Some("ctx".to_owned()),
        context_name: "kept".to_owned(),
        step,
    };
    block_on(run(fake, &job))
}

fn approval_required() -> Refusal {
    Refusal::Code(LivePageCode::ApprovalRequired)
}

#[test]
fn a_pressed_refresh_of_a_pinned_read_spends_no_approval() {
    let fake = Fake::default();
    let outcome = step(&fake, LiveStep::Refresh(binding()));
    assert!(matches!(outcome, LiveOutcome::Refreshed { .. }));
    assert_eq!(fake.count("call systemprompt crm_search_deals"), 1);
    assert_eq!(fake.count("approve+call"), 0);
}

#[test]
fn a_pressed_refresh_core_will_not_serve_as_a_read_approves_and_calls() {
    let fake = Fake {
        call_refusal: Some(approval_required()),
        ..Fake::default()
    };
    let outcome = step(&fake, LiveStep::Refresh(binding()));
    assert!(matches!(outcome, LiveOutcome::Refreshed { .. }));
    assert_eq!(fake.count("call "), 1);
    assert_eq!(fake.count("approve+call"), 1);
}

#[test]
fn a_pressed_refresh_refused_for_another_reason_does_not_approve() {
    let fake = Fake {
        call_refusal: Some(Refusal::Code(LivePageCode::BlockedByPolicy)),
        ..Fake::default()
    };
    let outcome = step(&fake, LiveStep::Refresh(binding()));
    assert!(matches!(
        outcome,
        LiveOutcome::Refused(LiveRefusal::BlockedByPolicy)
    ));
    assert_eq!(fake.count("approve+call"), 0);
}

#[test]
fn a_refresh_on_its_own_reads_without_an_approval() {
    let fake = Fake::default();
    let outcome = step(&fake, LiveStep::AutoRefresh(binding()));
    assert!(matches!(outcome, LiveOutcome::Refreshed { .. }));
    assert_eq!(fake.count("approve+call"), 0);
}

#[test]
fn a_refresh_on_its_own_that_needs_an_approval_stops_without_one() {
    let fake = Fake {
        call_refusal: Some(approval_required()),
        ..Fake::default()
    };
    let outcome = step(&fake, LiveStep::AutoRefresh(binding()));
    assert!(matches!(outcome, LiveOutcome::Unrefreshed));
    assert_eq!(fake.count("call "), 1);
    assert_eq!(fake.count("approve+call"), 0);
}

#[test]
fn data_is_due_only_past_its_freshness() {
    let now = 10 * MINUTE;
    let bound = island(Some(aged(Some(60))));
    assert!(due(&bound, Some(now - 2 * MINUTE), now).is_some());
    assert!(due(&bound, Some(now - MINUTE / 6), now).is_none());
    assert!(due(&bound, None, now).is_some());
    assert!(due(&island(Some(aged(None))), None, now).is_none());
    assert!(due(&island(None), None, now).is_none());
    let mut manual = aged(Some(60));
    manual.freshness.refresh = Refresh::Manual;
    assert!(due(&island(Some(manual)), None, now).is_none());
}

fn found(b: Option<Binding>, state: ConsentState) -> Found {
    let island = island(b);
    let capabilities = serde_json::from_value(wire::manifest(&island)).ok();
    let view = LivePageManifestView {
        declared: true,
        capabilities,
        contract: None,
        servers: Vec::new(),
    };
    let permissions: Option<LivePagePermissions> = serde_json::from_value(json!({
        "capabilities": null,
        "contract_version": null,
        "revision": null,
        "writer": true,
        "viewer": {"id": "user-me", "name": "Me", "email": null, "owner": true},
        "states": {"mcp:systemprompt": state},
        "servers": [],
    }))
    .ok();
    assert!(permissions.is_some());
    Found {
        document: DOC.to_owned(),
        revision: Some("rev-1".to_owned()),
        island,
        view: Some(view),
        permissions,
    }
}

fn listed(app: &mut LiveApp, f: Found) -> usize {
    on_event(
        app,
        KeptHeard::Listed {
            session: session(3).to_string(),
            found: vec![f],
        },
    );
    app.take_effects()
        .iter()
        .filter(|e| {
            matches!(e, Effect::Kept(KeptFx(KeptEffect::Live(job)))
                if matches!(job.step, LiveStep::AutoRefresh(_)))
        })
        .count()
}

fn listing_app() -> LiveApp {
    let mut app = open_session();
    on_event(&mut app, KeptHeard::Book(KeptBook::default()));
    app.take_effects();
    app
}

#[test]
fn a_stale_allowed_bound_document_refreshes_once_on_its_own() {
    let mut app = listing_app();
    let granted = || found(Some(aged(Some(60))), ConsentState::Granted);
    assert_eq!(listed(&mut app, granted()), 1);
    assert_eq!(listed(&mut app, granted()), 0);
}

#[test]
fn no_refresh_on_its_own_without_consent_freshness_or_binding() {
    let mut app = listing_app();
    assert_eq!(
        listed(&mut app, found(Some(aged(Some(60))), ConsentState::Prompt)),
        0
    );
    assert_eq!(
        listed(&mut app, found(Some(aged(None)), ConsentState::Granted)),
        0
    );
    assert_eq!(listed(&mut app, found(None, ConsentState::Granted)), 0);
}

#[test]
fn an_unserved_refresh_on_its_own_leaves_the_row_stale_and_unrefused() {
    let mut app = listing_app();
    listed(&mut app, found(Some(aged(Some(60))), ConsentState::Granted));
    on_event(
        &mut app,
        KeptHeard::Live {
            row: doc_row(DOC),
            document: DOC.to_owned(),
            outcome: LiveOutcome::Unrefreshed,
            made_context: None,
        },
    );
    let live = app
        .transcript
        .artifacts
        .get(&doc_row(DOC))
        .map(|a| a.look.kept.live.clone());
    let live = live.unwrap_or_else(|| panic!("the listed row"));
    assert_eq!(live.refused, None);
    assert_ne!(live.fresh, Freshness::Refreshing);
    assert!(app.take_effects().is_empty());
}
