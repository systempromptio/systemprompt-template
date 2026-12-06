// Keeping and the live side: Keep, Pin, the declare line, consent,
// Refresh and actions, under the recording port.

use systemprompt_ui_sections::artifact::{
    ActionKind, ArtifactAnswer, ArtifactAsked, ArtifactIntent, ArtifactProblem, ArtifactRequest,
    Consent, Declared, Freshness, KeepPhase, KeptItem, KeptRef, LiveAction, LiveSource, Stamp,
    answer, dispatch, enter,
};

use super::{Fake, holding, id, list, table, text};

pub(crate) fn kept_ref() -> KeptRef {
    KeptRef {
        document: "doc-1".into(),
        revision: Some("r1".into()),
        folder: None,
    }
}

pub(crate) fn source(declared: Declared) -> LiveSource {
    LiveSource {
        server: "systemprompt".into(),
        server_name: "systemprompt.io".into(),
        tools: vec!["crm_search_deals".into()],
        declared,
    }
}

pub(crate) fn tool_action() -> LiveAction {
    LiveAction {
        id: "close".into(),
        label: "Close deal".into(),
        kind: ActionKind::Tool {
            server: "systemprompt".into(),
            server_name: "systemprompt.io".into(),
            tool: "crm_update_deal".into(),
            summary: vec![],
            input: "{}".into(),
        },
    }
}

pub(crate) fn prompt_action() -> LiveAction {
    LiveAction {
        id: "ask".into(),
        label: "Ask".into(),
        kind: ActionKind::Prompt {
            text: "Why?".into(),
        },
    }
}

pub(crate) fn item(row: &str, declared: Option<Declared>) -> KeptItem {
    KeptItem {
        id: id(row),
        title: row.to_owned(),
        body: table(),
        kept: kept_ref(),
        pinned: false,
        source: declared.map(source),
        actions: vec![tool_action(), prompt_action()],
        stamp: None,
    }
}

pub(crate) fn kept(declared: Option<Declared>) -> Fake {
    let mut fake = holding("a", table());
    answer(
        &mut fake,
        ArtifactAnswer::KeptListed {
            conversation: id("chat"),
            items: vec![item("a", declared)],
        },
    );
    fake.asked.clear();
    fake
}

pub(crate) fn live(fake: &Fake) -> &systemprompt_ui_sections::artifact::Live {
    &fake.state.get(&id("a")).unwrap().look.kept.live
}

pub(crate) fn stamp() -> Stamp {
    Stamp {
        at_ms: 1,
        shown: "now".into(),
    }
}

#[test]
fn enter_reads_then_reads_kept() {
    let mut fake = Fake::default();
    enter(&mut fake, id("chat"));
    assert_eq!(
        fake.asked,
        vec![
            ArtifactRequest::Read(id("chat")),
            ArtifactRequest::ReadKept(id("chat"))
        ]
    );
}

#[test]
fn keep_then_kept_and_refused_then_retry() {
    let mut fake = holding("a", list(true));
    dispatch(&mut fake, ArtifactIntent::Keep(id("a")));
    assert!(matches!(fake.asked[0], ArtifactRequest::Keep { .. }));
    dispatch(&mut fake, ArtifactIntent::Keep(id("a")));
    assert_eq!(fake.asked.len(), 1, "nothing while keeping");
    answer(
        &mut fake,
        ArtifactAnswer::Refused {
            asked: ArtifactAsked::Keep(id("a")),
            problem: ArtifactProblem::Unwritable,
        },
    );
    let phase = &fake.state.get(&id("a")).unwrap().look.kept.phase;
    assert_eq!(*phase, KeepPhase::Failed(ArtifactProblem::Unwritable));
    dispatch(&mut fake, ArtifactIntent::Keep(id("a")));
    answer(
        &mut fake,
        ArtifactAnswer::Kept {
            id: id("a"),
            kept: kept_ref(),
        },
    );
    assert_eq!(
        fake.state.get(&id("a")).unwrap().look.kept.phase,
        KeepPhase::Kept(kept_ref())
    );
    dispatch(&mut fake, ArtifactIntent::Keep(id("a")));
    assert_eq!(fake.asked.len(), 3, "a kept copy can be updated");
}

#[test]
fn pin_toggles_and_requests() {
    let mut fake = kept(None);
    dispatch(&mut fake, ArtifactIntent::Pin(id("a")));
    assert!(fake.state.get(&id("a")).unwrap().look.kept.pinned);
    dispatch(&mut fake, ArtifactIntent::Unpin(id("a")));
    assert_eq!(
        fake.asked[1],
        ArtifactRequest::Pin {
            id: id("a"),
            pinned: false
        }
    );
}

#[test]
fn refresh_does_nothing_when_undeclared() {
    let mut fake = kept(Some(Declared::Proposed));
    dispatch(&mut fake, ArtifactIntent::Refresh(id("a")));
    assert_eq!(fake.asked.len(), 0);
}

#[test]
fn refresh_asks_for_consent_then_runs_once_granted() {
    let mut fake = kept(Some(Declared::Confirmed));
    dispatch(&mut fake, ArtifactIntent::Refresh(id("a")));
    assert_eq!(fake.asked.len(), 0);
    assert_eq!(live(&fake).consent, Consent::Asking);
    dispatch(&mut fake, ArtifactIntent::AllowConnector(id("a")));
    assert!(matches!(
        fake.asked[0],
        ArtifactRequest::Consent { allow: true, .. }
    ));
    answer(
        &mut fake,
        ArtifactAnswer::Consented {
            id: id("a"),
            granted: true,
        },
    );
    assert_eq!(
        fake.asked[1],
        ArtifactRequest::Refresh {
            id: id("a"),
            document: "doc-1".into()
        }
    );
    assert_eq!(live(&fake).fresh, Freshness::Refreshing);
}

#[test]
fn refreshed_replaces_body_without_shelf_or_tell_then_ages() {
    let mut fake = kept(Some(Declared::Confirmed));
    let shelved = fake
        .state
        .get(&id("a"))
        .unwrap()
        .look
        .shelf
        .versions()
        .count();
    answer(
        &mut fake,
        ArtifactAnswer::Refreshed {
            id: id("a"),
            body: text("x"),
            stamp: stamp(),
            missing: vec![],
        },
    );
    let art = fake.state.get(&id("a")).unwrap();
    assert_eq!(art.body, Some(text("x")));
    assert_eq!(art.look.shelf.versions().count(), shelved);
    assert_eq!(fake.asked.len(), 0);
    assert_eq!(live(&fake).fresh, Freshness::Fresh);
    answer(&mut fake, ArtifactAnswer::Aged(id("a")));
    assert_eq!(live(&fake).fresh, Freshness::Stale);
}
