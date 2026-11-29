//! Decisions the app state makes without a window.
//!
//! Where a submission goes,
//! whether a project load still applies, which session a loaded project
//! reopens, whether a session belongs to the open project, which project a
//! linked session opens in, and how a diff load lands on the diffs already
//! shown.

use std::path::{Path, PathBuf};

use systemprompt_engine::store::{ProjectId, Session, SessionId};

use systemprompt_engine::run::CommandInfo;
use systemprompt_harness::client::screen::composer::{Intent, Submission, classify};

/// Where the composer's submission goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitRoute {
    Nothing,
    Session(Intent),
    NewSession(Submission),
}

pub fn submit_route(
    submission: Submission,
    has_session: bool,
    commands: &[CommandInfo],
) -> SubmitRoute {
    if submission.is_empty() {
        SubmitRoute::Nothing
    } else if has_session {
        SubmitRoute::Session(classify(submission, commands))
    } else {
        SubmitRoute::NewSession(submission)
    }
}

pub fn load_applies(open: Option<&Path>, loaded: &Path) -> bool {
    open.is_some_and(|open| open == loaded)
}

pub fn session_to_restore(
    current: Option<&SessionId>,
    last: Option<SessionId>,
    listed: impl Fn(&SessionId) -> bool,
) -> Option<SessionId> {
    if current.is_some() {
        return None;
    }
    last.filter(|id| listed(id))
}

pub const fn restore_shows_session(route_is_session: bool) -> bool {
    route_is_session
}

/// Where a session opened by link is shown: `Stay` keeps the open project
/// (the session's own, or the session's directory is missing), and
/// `Switch` makes the session's directory the open project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkedSessionProject {
    Stay,
    Switch(PathBuf),
}

pub fn linked_session_project(
    open: Option<&Path>,
    session: &Path,
    session_exists: bool,
) -> LinkedSessionProject {
    if open == Some(session) || !session_exists {
        LinkedSessionProject::Stay
    } else {
        LinkedSessionProject::Switch(session.to_path_buf())
    }
}

pub fn owns(project: Option<&ProjectId>, directory: &Path, session: &Session) -> bool {
    project.map_or_else(
        || session.directory == directory,
        |id| &session.project_id == id,
    )
}

pub fn settle_diffs<T, E>(shown: &mut Vec<T>, result: Result<Vec<T>, E>) -> Result<(), E> {
    *shown = result?;
    Ok(())
}
