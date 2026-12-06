//! The kept artifact's wire as the live check found it: every live-page call
//! carries the chat's owned context, a chat without one is given one (or the
//! Keep fails in words), a stale write goes over the head the 409 names, a
//! 401 is a sign-in to renew, and a tool outside the manifest is said apart
//! from an undeclared one.

use systemprompt_models::documents::live_pages::LivePageCode;
use systemprompt_ui_sections::artifact::{ArtifactSay, LiveRefusal};
use systemprompt_ui_sections::row::RowRef;

use super::super::artifact::kept::broker::{Refusal, refusal_of};
use super::super::artifact::kept::broker_content::{context_of, stale_head};
use super::super::artifact::kept::keep::keep;
use super::super::artifact::kept::live::{LiveJob, LiveOutcome, LiveStep, run_owned};
use super::super::artifact::kept::refusal;
use super::kept_artifacts::{Fake, binding, block_on, job, record};

#[test]
fn a_stale_body_names_the_head() {
    let body = br#"{"code":"conflict_error","error_key":"stale_base","detail":{"head_revision":"rev-9","head_content_sha256":"ab","base_revision":"rev-1","written_by":"u","actor_kind":"user","at":"t"}}"#;
    assert_eq!(stale_head(body).as_deref(), Some("rev-9"));
    assert_eq!(stale_head(b"{}"), None);
}

#[test]
fn a_401_is_a_sign_in_whatever_its_body() {
    let body = br#"{"code":"unauthorized","message":"expired"}"#;
    assert_eq!(refusal_of(401, body), Refusal::Code(LivePageCode::Reauth));
    let refused = br#"{"error":"x","error_key":"not_in_manifest"}"#;
    assert_eq!(
        refusal_of(403, refused),
        Refusal::Code(LivePageCode::NotInManifest)
    );
    assert_eq!(refusal_of(503, b"{}"), Refusal::Failed);
}

#[test]
fn a_new_context_is_read_from_the_data_envelope() {
    assert_eq!(
        context_of(br#"{"data":{"context_id":"c-1"}}"#).as_deref(),
        Some("c-1")
    );
    assert_eq!(context_of(b"{}"), None);
}

#[test]
fn a_stale_rewrite_goes_over_the_named_head_without_reading() {
    let fake = Fake {
        stale_first: true,
        stale_head: Some("rev-9".to_owned()),
        ..Fake::default()
    };
    let landed = block_on(keep(&fake, job(Some(record())))).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(landed.revision, "rev-2");
    assert_eq!(
        fake.lines(),
        ["context", "put doc-1 rev-1", "put doc-1 rev-9"]
    );
}

#[test]
fn a_context_that_cannot_be_made_fails_the_keep_in_words() {
    let fake = Fake {
        no_context: true,
        ..Fake::default()
    };
    let refused = block_on(keep(&fake, job(None))).err();
    assert_eq!(refused, Some(Refusal::NoContext));
    assert_eq!(fake.count("import"), 0);
    let said = refusal::of(Refusal::NoContext);
    assert_eq!(said, LiveRefusal::NoContext);
    assert_eq!(said.say(), ArtifactSay::LiveNoContext);
}

#[test]
fn a_chat_without_a_context_is_given_one_before_its_first_call() {
    let fake = Fake::default();
    let job = LiveJob {
        row: RowRef("art-1".to_owned()),
        document: "doc-1".to_owned(),
        context: None,
        context_name: "kept".to_owned(),
        step: LiveStep::Refresh(binding()),
    };
    let (outcome, made) = block_on(run_owned(&fake, &job));
    assert!(matches!(outcome, LiveOutcome::Refreshed { .. }));
    assert_eq!(made.as_deref(), Some("ctx"));
    assert_eq!(
        fake.lines(),
        ["context", "call systemprompt crm_search_deals ctx"]
    );
    let held = LiveJob {
        context: Some("mine".to_owned()),
        ..job
    };
    let (_, made) = block_on(run_owned(&fake, &held));
    assert_eq!(made, None);
}

#[test]
fn every_refusal_the_live_check_saw_is_said_in_words() {
    for code in [
        LivePageCode::BlockedByPolicy,
        LivePageCode::BadRequest,
        LivePageCode::ApprovalRequired,
        LivePageCode::NotInManifest,
        LivePageCode::Reauth,
    ] {
        let said = refusal::code(code);
        assert_ne!(said, LiveRefusal::Failed, "{code:?}");
        assert_ne!(said.say(), said.next(), "{code:?}");
    }
    assert_ne!(
        refusal::code(LivePageCode::NotInManifest),
        refusal::code(LivePageCode::NotDeclared)
    );
}
