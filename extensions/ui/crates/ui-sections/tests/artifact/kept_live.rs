// The live side of a kept artifact: refusals in words, actions, the
// kept listing, editability and the fingerprint.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactIntent, ArtifactRequest, Declared, Freshness, KeepPhase, LiveRefusal,
    answer, dispatch, editable_now,
};

use super::kept::{item, kept, live, stamp};
use super::{holding, id, table};

#[test]
fn every_refusal_has_words_and_a_next_step() {
    use LiveRefusal::*;
    for refusal in [
        Reauth,
        NeedsReauth,
        NotConnected,
        BlockedByPolicy,
        ApprovalRequired,
        ToolError,
        Unavailable,
        NotDeclared,
        NotWriter,
        Conflict,
        TooLarge,
        Invalid,
        Offline,
        Failed,
        Withheld,
    ] {
        for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
            assert_ne!(refusal.say().text(locale), "");
            assert_ne!(refusal.next().text(locale), "");
        }
        assert_ne!(refusal.say(), refusal.next());
    }
    assert_eq!(
        Reauth.next().text(Locale::En),
        "Sign in again, then press Refresh."
    );
}

#[test]
fn a_refusal_while_refreshing_fails_and_not_declared_proposes() {
    let mut fake = kept(Some(Declared::Confirmed));
    answer(
        &mut fake,
        ArtifactAnswer::Consented {
            id: id("a"),
            granted: true,
        },
    );
    dispatch(&mut fake, ArtifactIntent::Refresh(id("a")));
    answer(
        &mut fake,
        ArtifactAnswer::LiveRefused {
            id: id("a"),
            refusal: LiveRefusal::NotDeclared,
        },
    );
    assert_eq!(live(&fake).fresh, Freshness::Failed);
    assert_eq!(
        live(&fake).source.as_ref().unwrap().declared,
        Declared::Proposed
    );
}

#[test]
fn actions_prompt_sends_tool_asks_once_and_decisions_clear() {
    let mut fake = kept(Some(Declared::Confirmed));
    dispatch(
        &mut fake,
        ArtifactIntent::RunAction {
            id: id("a"),
            action: "ask".into(),
        },
    );
    assert_eq!(
        fake.asked[0],
        ArtifactRequest::Prompt {
            id: id("a"),
            text: "Why?".into()
        }
    );
    dispatch(
        &mut fake,
        ArtifactIntent::RunAction {
            id: id("a"),
            action: "close".into(),
        },
    );
    dispatch(
        &mut fake,
        ArtifactIntent::RunAction {
            id: id("a"),
            action: "close".into(),
        },
    );
    assert_eq!(fake.asked.len(), 2);
    assert!(matches!(fake.asked[1], ArtifactRequest::AskAction { .. }));
    dispatch(
        &mut fake,
        ArtifactIntent::ActionDecided {
            id: id("a"),
            action: "close".into(),
            allow: false,
        },
    );
    assert_eq!(live(&fake).asking, None);
    dispatch(
        &mut fake,
        ArtifactIntent::RunAction {
            id: id("a"),
            action: "close".into(),
        },
    );
    dispatch(
        &mut fake,
        ArtifactIntent::ActionDecided {
            id: id("a"),
            action: "close".into(),
            allow: true,
        },
    );
    assert!(matches!(fake.asked[3], ArtifactRequest::RunAction { .. }));
    answer(
        &mut fake,
        ArtifactAnswer::ActionRan {
            id: id("a"),
            action: "close".into(),
        },
    );
    assert_eq!(
        (live(&fake).asking.clone(), live(&fake).running.clone()),
        (None, None)
    );
}

#[test]
fn kept_listing_attaches_and_adds_doc_rows() {
    let mut fake = holding("a", table());
    let mut doc = item("doc:x", None);
    doc.pinned = true;
    answer(
        &mut fake,
        ArtifactAnswer::KeptListed {
            conversation: id("chat"),
            items: vec![item("a", None), doc],
        },
    );
    assert_eq!(fake.state.count(), 2);
    assert!(matches!(
        fake.state.get(&id("a")).unwrap().look.kept.phase,
        KeepPhase::Kept(_)
    ));
    assert_eq!(fake.state.pinned_first()[0].id, id("doc:x"));
}

#[test]
fn a_bound_artifact_is_not_editable_now() {
    let fake = kept(Some(Declared::Confirmed));
    assert!(!editable_now(fake.state.get(&id("a")).unwrap()));
    let plain = holding("b", table());
    assert!(editable_now(plain.state.get(&id("b")).unwrap()));
}

#[test]
fn the_fingerprint_moves_with_kept_fields() {
    let mut fake = kept(Some(Declared::Confirmed));
    let mut seen = vec![fake.state.fingerprint()];
    dispatch(&mut fake, ArtifactIntent::Pin(id("a")));
    seen.push(fake.state.fingerprint());
    dispatch(&mut fake, ArtifactIntent::Refresh(id("a")));
    seen.push(fake.state.fingerprint());
    answer(
        &mut fake,
        ArtifactAnswer::Refreshed {
            id: id("a"),
            body: table(),
            stamp: stamp(),
            missing: vec!["x".into()],
        },
    );
    seen.push(fake.state.fingerprint());
    seen.dedup();
    assert_eq!(seen.len(), 4);
}
