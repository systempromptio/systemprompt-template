//! What the live feed does to an open session model and to the sidebar list.

use std::path::PathBuf;

use systemprompt_engine::run::{EngineEvent, ErrorKind, RunStatus, SessionFailure};
use systemprompt_engine::store::{Change, Message, SessionId};
use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase};
use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_harness::client::screen::transcript::ModelEffect;
use systemprompt_harness_views::state::session_model::SessionModel;

use crate::transcript_client::fixtures::{loaded, user};

fn updated(
    model: &SessionModel,
    edit: impl FnOnce(&mut systemprompt_engine::store::Session),
) -> Option<Change> {
    let mut session = model.session.clone()?;
    edit(&mut session);
    Some(Change::SessionUpdated(Box::new(session)))
}

#[test]
fn a_session_update_brings_its_new_title_and_folder() {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let change = updated(&model, |session| {
        session.title = "Ship the parser".to_owned();
        session.directory = PathBuf::from("/moved");
    });
    assert!(change.is_some());
    if let Some(change) = change {
        assert_eq!(model.apply_change(&change), ModelEffect::Changed);
    }
    assert!(
        matches!(model.header(), HeaderState::Ready(header) if header.title.as_deref() == Some("Ship the parser"))
    );
    let folder = model
        .session
        .as_ref()
        .map(|session| session.directory.clone());
    assert_eq!(folder, Some(PathBuf::from("/moved")));
}

#[test]
fn a_message_written_twice_is_listed_once_and_a_removed_one_leaves() {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let prompt = Message::from(user(&id));
    assert_eq!(
        model.apply_change(&Change::MessageUpdated(prompt.clone())),
        ModelEffect::Changed
    );
    assert_eq!(
        model.apply_change(&Change::MessageUpdated(prompt.clone())),
        ModelEffect::Unchanged
    );
    assert_eq!(model.messages.len(), 1);
    let removed = Change::MessageRemoved {
        session_id: id,
        message_id: prompt.id().clone(),
    };
    assert_eq!(model.apply_change(&removed), ModelEffect::Changed);
    assert!(model.messages.is_empty());
}

#[test]
fn the_run_status_follows_the_feed_and_a_session_error_is_cleared_by_the_next_run() {
    let id = SessionId::mint(&crate::IDS);
    let mut model = loaded(&id);
    let status = |status| EngineEvent::Status {
        session: id.clone(),
        status,
    };
    assert_eq!(
        model.apply_event(&status(RunStatus::Busy)),
        ModelEffect::Changed
    );
    assert_ne!(RunPhase::from(&model.status), RunPhase::Idle);
    let failure = SessionFailure {
        kind: ErrorKind::Model,
        message: "model unavailable".to_owned(),
    };
    let failed = EngineEvent::SessionError {
        session: id.clone(),
        error: failure.clone(),
    };
    assert_eq!(model.apply_event(&failed), ModelEffect::Changed);
    assert_eq!(
        model.apply_event(&status(RunStatus::Idle)),
        ModelEffect::Changed
    );
    assert_eq!(model.error, Some(failure));
    assert_eq!(RunPhase::from(&model.status), RunPhase::Idle);
    model.apply_event(&status(RunStatus::Busy));
    assert_eq!(model.error, None);
}

#[test]
fn listing_the_same_session_again_changes_nothing() {
    let id = SessionId::mint(&crate::IDS);
    let model = loaded(&id);
    let mut list = SessionList::default();
    assert!(
        model
            .session
            .clone()
            .is_some_and(|session| list.upsert(session))
    );
    assert!(
        !model
            .session
            .clone()
            .is_some_and(|session| list.upsert(session))
    );
    assert_eq!(list.roots().len(), 1);
}
