//! Sessions to build the screen models from.

use std::path::PathBuf;

use systemprompt::engine::store::{ProjectId, SessionId};
use systemprompt_models::session::{DiffSummary, JsonMap, Session};

const PROJECT: &str = "prj_00000000000010000000000002";

pub(crate) fn id(n: u32) -> SessionId {
    SessionId::parse(&format!("ses_000000000000100000000{n:05}")).unwrap()
}

pub(crate) fn session(n: u32, title: &str, updated_at: i64) -> Session {
    Session {
        id: id(n),
        project_id: ProjectId::parse(PROJECT).unwrap(),
        parent_id: None,
        directory: PathBuf::from("/work/project"),
        title: title.to_owned(),
        agent: None,
        model: None,
        permission: None,
        revert: None,
        summary: DiffSummary::default(),
        metadata: JsonMap::new(),
        created_at: updated_at,
        updated_at,
        archived_at: None,
    }
}

pub(crate) fn child(n: u32, parent: u32, title: &str, updated_at: i64) -> Session {
    Session {
        parent_id: Some(id(parent)),
        ..session(n, title, updated_at)
    }
}

pub(crate) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

// One clock for every id the tests mint, so ids a test compares are ordered.
pub(crate) static IDS: systemprompt_identifiers::engine::IdClock =
    systemprompt_identifiers::engine::IdClock::new();
