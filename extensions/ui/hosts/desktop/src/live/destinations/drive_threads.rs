//! The open document's comment threads: core's `comment_threads` reduced
//! to the rows the preview draws, and Reply and Resolve carried to the
//! instance, each press shown in flight until it lands and its refusal
//! named under the thread.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use systemprompt_harness::client::screen::drive::CommentThread;
use systemprompt_identifiers::{DocumentCommentId, DocumentId};
use systemprompt_models::documents::client::DriveComment;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::drive::{CommentLine, PreviewThreads, ThreadAct, ThreadLine};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::drive::{DriveEffect, DriveProblem, words};
use super::drive_model::when;

/// The threads' presses as this window holds them, keyed by each thread's
/// first comment: the reply field and the thread it answers, and where a
/// reply or a resolve on each thread stands.
#[derive(Debug, Clone, Default)]
pub struct ThreadsState {
    pub reply: TextEdit,
    pub replying: Option<String>,
    pub replies: BTreeMap<String, ThreadAct>,
    pub resolves: BTreeMap<String, ThreadAct>,
}

/// A thread's press as it went out: the document and the thread it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadTarget {
    pub document: DocumentId,
    pub thread: DocumentCommentId,
}

fn comment_line(comment: &DriveComment, now: DateTime<Utc>) -> CommentLine {
    CommentLine {
        id: RowRef(comment.id.to_string()),
        author: comment
            .author_name
            .clone()
            .unwrap_or_else(|| comment.author_user_id.to_string()),
        body: comment.body.clone(),
        when: when(&comment.created_at, now),
    }
}

fn thread_line(thread: &CommentThread, state: &ThreadsState, now: DateTime<Utc>) -> ThreadLine {
    let key = thread.root.id.to_string();
    let comments = std::iter::once(&thread.root)
        .chain(&thread.replies)
        .map(|c| comment_line(c, now))
        .collect();
    ThreadLine {
        comments,
        resolved: thread.is_resolved(),
        replying: state.replying.as_deref() == Some(key.as_str()),
        reply: state.replies.get(&key).cloned().unwrap_or_default(),
        resolve: state.resolves.get(&key).cloned().unwrap_or_default(),
        id: RowRef(key),
    }
}

#[must_use]
pub fn preview_threads(
    read: Option<&Result<Vec<CommentThread>, DriveProblem>>,
    state: &ThreadsState,
    now: DateTime<Utc>,
) -> PreviewThreads {
    match read {
        None => PreviewThreads::Loading,
        Some(Ok(threads)) => {
            PreviewThreads::Ready(threads.iter().map(|t| thread_line(t, state, now)).collect())
        },
        Some(Err(problem)) => PreviewThreads::Failed {
            cause: words(*problem).to_owned(),
        },
    }
}

fn thread_target(app: &LiveApp, key: &str) -> Option<ThreadTarget> {
    let open = app.drive.open.as_ref()?;
    let threads = open.read.as_ref()?.threads.as_ref().ok()?;
    let thread = threads.iter().find(|t| t.root.id.to_string() == key)?;
    Some(ThreadTarget {
        document: open.id.clone(),
        thread: thread.root.id.clone(),
    })
}

pub fn reply_to(app: &mut LiveApp, row: &RowRef) {
    app.drive.threads.reply.clear();
    app.drive.threads.replies.remove(&row.0);
    app.drive.threads.replying = Some(row.0.clone());
}

pub fn cancel_reply(app: &mut LiveApp) {
    app.drive.threads.reply.clear();
    app.drive.threads.replying = None;
}

pub fn send_reply(app: &mut LiveApp) {
    let Some(key) = app.drive.threads.replying.clone() else {
        return;
    };
    let body = app.drive.threads.reply.text.trim().to_owned();
    if body.is_empty() || app.drive.threads.replies.get(&key) == Some(&ThreadAct::Sending) {
        return;
    }
    let Some(target) = thread_target(app, &key) else {
        return;
    };
    app.drive.threads.replies.insert(key, ThreadAct::Sending);
    app.push(Effect::Drive(DriveEffect::Reply { target, body }));
}

pub fn resolve_thread(app: &mut LiveApp, row: &RowRef) {
    let key = row.0.clone();
    if app.drive.threads.resolves.get(&key) == Some(&ThreadAct::Sending) {
        return;
    }
    let Some(target) = thread_target(app, &key) else {
        return;
    };
    app.drive.threads.resolves.insert(key, ThreadAct::Sending);
    app.push(Effect::Drive(DriveEffect::ResolveThread(target)));
}

impl LiveApp {
    // Why: a landed reply or resolve reads the document's threads again, so
    // the thread shows as the instance now holds it; a refusal stays on the
    // thread with its cause until the next press.
    pub(in super::super) fn on_thread_answer(
        &mut self,
        target: ThreadTarget,
        resolve: bool,
        result: Result<(), DriveProblem>,
    ) {
        let key = target.thread.to_string();
        let acts = if resolve {
            &mut self.drive.threads.resolves
        } else {
            &mut self.drive.threads.replies
        };
        match result {
            Ok(()) => {
                acts.remove(&key);
                if !resolve && self.drive.threads.replying.as_deref() == Some(key.as_str()) {
                    self.drive.threads.replying = None;
                    self.drive.threads.reply.clear();
                }
                if self
                    .drive
                    .open
                    .as_ref()
                    .is_some_and(|o| o.id == target.document)
                {
                    self.push(Effect::Drive(DriveEffect::Preview(target.document)));
                }
            },
            Err(problem) => {
                acts.insert(
                    key,
                    ThreadAct::Refused {
                        cause: words(problem).to_owned(),
                    },
                );
            },
        }
    }
}
