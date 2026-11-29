//! A session title that arrives on the feed while the session snapshot is
//! still loading.

use systemprompt_engine::run::RunStatus;
use systemprompt_engine::store::{Change, SessionId};
use systemprompt_harness::client::screen::session_header::HeaderState;
use systemprompt_harness_views::state::session_model::{SessionModel, Snapshot};

use crate::transcript_client::fixtures::loaded;

#[test]
fn a_title_from_the_feed_shows_before_the_snapshot_arrives() {
    let id = SessionId::mint(&crate::IDS);
    let seeded = loaded(&id);
    let mut model = SessionModel::new(id);
    let mut session = seeded.session.clone();
    if let Some(session) = session.as_mut() {
        session.title = "Generated title".to_owned();
    }
    if let Some(session) = session {
        model.apply_change(&Change::SessionUpdated(Box::new(session)));
    }
    assert!(
        matches!(model.header(), HeaderState::Ready(header) if header.title.as_deref() == Some("Generated title"))
    );
}

#[test]
#[ignore = "parity ledger: the snapshot replaces the session wholesale, so a title that arrived while it was read is lost"]
fn a_title_that_arrived_while_the_snapshot_was_read_survives_its_load() {
    let id = SessionId::mint(&crate::IDS);
    let seeded = loaded(&id);
    let stale = seeded.session.clone();
    let mut model = SessionModel::new(id);
    let mut session = seeded.session.clone();
    if let Some(session) = session.as_mut() {
        session.title = "Generated title".to_owned();
        session.updated_at += 1;
    }
    if let Some(session) = session {
        model.apply_change(&Change::SessionUpdated(Box::new(session)));
    }
    model.load(Snapshot {
        session: stale,
        messages: Vec::new(),
        todos: Vec::new(),
        permissions: Vec::new(),
        questions: Vec::new(),
        status: RunStatus::Idle,
    });
    assert!(
        matches!(model.header(), HeaderState::Ready(header) if header.title.as_deref() == Some("Generated title"))
    );
}
