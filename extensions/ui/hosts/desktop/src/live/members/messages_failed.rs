//! How a failed answer from the messaging member is held: a read that fails
//! once content is shown keeps the content, a thread that is gone or refused
//! says so, a failed step is said where the person is, and a failed browse
//! keeps its list.

use systemprompt_messaging_wire::{ChannelSummary, ConversationId};
use systemprompt_ui_views::business::{ThreadProblem, message_problem_in};
use systemprompt_ui_views::governance::PageLoad;

use super::super::LiveApp;
use super::super::toasts::SEND_FAILED;
use super::error::MembersError;
use super::messages_model::problem;

pub(super) const fn missing(cause: &MembersError) -> Option<ThreadProblem> {
    match cause {
        MembersError::Forbidden | MembersError::NotAMember => Some(ThreadProblem::Forbidden),
        MembersError::Answered { status: 404, .. } => Some(ThreadProblem::NotFound),
        MembersError::Answered { status: 403, .. } => Some(ThreadProblem::Forbidden),
        _ => None,
    }
}

pub(super) fn read_failed(app: &LiveApp, was: &PageLoad, cause: &MembersError) -> PageLoad {
    tracing::debug!(error = %cause, "a messaging read failed");
    match was {
        PageLoad::Ready | PageLoad::Stale { .. } => was.clone(),
        _ => PageLoad::Failed {
            cause: message_problem_in(app.locale, problem(cause)).to_owned(),
        },
    }
}

pub(super) fn thread_failed(app: &mut LiveApp, id: &ConversationId, cause: &MembersError) {
    let load = app
        .members
        .messages
        .open
        .as_ref()
        .filter(|t| t.id == *id)
        .map(|t| read_failed(app, &t.load, cause));
    let Some(thread) = app.members.messages.open.as_mut().filter(|t| t.id == *id) else {
        return;
    };
    if let Some(why) = missing(cause) {
        thread.problem = Some(why);
        return;
    }
    if let Some(load) = load {
        thread.load = load;
    }
}

pub(super) fn step_failed(app: &mut LiveApp, cause: &MembersError) {
    tracing::debug!(error = %cause, "a messaging step failed");
    let state = &mut app.members.messages;
    let held = if let Some(thread) = state.open.as_mut() {
        thread.failed = Some(cause.clone());
        true
    } else if let Some(form) = state.compose.as_mut() {
        form.failed = Some(cause.clone());
        true
    } else {
        false
    };
    if !held {
        let said = message_problem_in(app.locale, problem(cause)).to_owned();
        app.toast_failure(SEND_FAILED, said, None);
    }
}

pub(super) fn browsed(app: &mut LiveApp, result: Result<Vec<ChannelSummary>, MembersError>) {
    let failed = result
        .as_ref()
        .err()
        .zip(app.members.messages.browse.as_ref())
        .map(|(cause, b)| read_failed(app, &b.load, cause));
    let Some(browse) = app.members.messages.browse.as_mut() else {
        return;
    };
    match (result, failed) {
        (Ok(channels), _) => {
            browse.load = if channels.is_empty() {
                PageLoad::Empty
            } else {
                PageLoad::Ready
            };
            browse.channels = channels;
        },
        (Err(_), Some(load)) => browse.load = load,
        (Err(_), None) => {},
    }
}
