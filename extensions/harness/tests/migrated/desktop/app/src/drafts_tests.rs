//! Drafts kept per session while the composer moves between sessions.

use systemprompt_engine::store::SessionId;
use systemprompt_harness_views::composer::drafts::{Draft, Drafts};

fn draft(text: &str) -> Draft {
    Draft {
        text: text.to_owned(),
        attachments: Vec::new(),
    }
}

#[test]
fn a_kept_draft_comes_back_once() {
    let session = SessionId::mint(&crate::IDS);
    let mut drafts = Drafts::default();
    drafts.keep(Some(session.clone()), draft("half a thought"));
    assert_eq!(drafts.take(Some(&session)), draft("half a thought"));
    assert!(drafts.take(Some(&session)).is_empty());
}

#[test]
fn drafts_of_two_sessions_are_kept_apart() {
    let first = SessionId::mint(&crate::IDS);
    let second = SessionId::mint(&crate::IDS);
    let mut drafts = Drafts::default();
    let arrived = drafts.switch(Some(first.clone()), Some(&second), draft("for the first"));
    assert!(arrived.is_empty());
    let back = drafts.switch(Some(second), Some(&first), draft("for the second"));
    assert_eq!(back, draft("for the first"));
}
