//! What a notification reads as: the words for a feed that cannot be read,
//! its row reference, the subject its row draws, and where opening it leads
//! in this window ([`Lead`]).

use chrono::{Local, Utc};
use systemprompt_device::view::SyncErrorKind;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::sidebar::SessionList;
use systemprompt_harness::members::notifications::{Notification, NotificationId};
use systemprompt_identifiers::{BrainFactId, DocumentId};
use systemprompt_ui_views::notifications::{InboxModel, Subject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::super::members;
use super::{brain, drive, governance};

const SESSION_SUBJECTS: [&str; 2] = ["session", "run"];
const APPROVAL_SUBJECTS: [&str; 2] = ["approval", "call"];
const DOCUMENT_SUBJECT: &str = "document";
const FACT_SUBJECT: &str = "brain_fact";
const CONVERSATION_SUBJECT: &str = "msg_conversation";

/// Where opening a notification leads: the session in the centre, a
/// conversation's thread in Messages, a document, fact or decision in the
/// working pane, or, for a subject this window has no page for, the inbox
/// row's own detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lead {
    Session(SessionId),
    Conversation(String),
    Document(String),
    Fact(String),
    Decision(String),
    Detail,
}

pub(super) const fn failing_words(kind: SyncErrorKind) -> &'static str {
    match kind {
        SyncErrorKind::Unreachable => "The instance cannot be reached.",
        SyncErrorKind::RateLimited => {
            "The instance asked this device to wait before reading again."
        },
        SyncErrorKind::Refused | SyncErrorKind::HarnessNotEnabledForUser => {
            "The instance refused to share your notifications."
        },
        SyncErrorKind::HarnessHostWithheld => "The instance does not serve this app.",
        SyncErrorKind::KeyChanged
        | SyncErrorKind::BadSignature
        | SyncErrorKind::Stale
        | SyncErrorKind::Invalid
        | SyncErrorKind::Insecure
        | SyncErrorKind::Service => "The instance's answer could not be read.",
    }
}

pub(super) fn row_of(id: &NotificationId) -> RowRef {
    RowRef(id.as_str().to_owned())
}

fn ids<'a>(
    notification: &'a Notification,
    kinds: &'static [&'static str],
) -> impl Iterator<Item = &'a str> + 'a {
    notification
        .subjects
        .iter()
        .filter(move |s| kinds.contains(&s.kind.as_str()))
        .map(|s| s.id.as_str())
}

// Why: an instance's session or run is opened here only when it is one of
// the sessions this window lists.
fn listed_session(notification: &Notification, sessions: &SessionList) -> Option<SessionId> {
    ids(notification, &SESSION_SUBJECTS)
        .find_map(|id| SessionId::parse(id).ok().filter(|id| sessions.contains(id)))
}

// Why: the action's document wins over the subjects, as core's inbox reads
// where a notification leads.
fn document(notification: &Notification) -> Option<String> {
    notification
        .action
        .document_id
        .as_ref()
        .map(|d| d.as_str().to_owned())
        .or_else(|| {
            ids(notification, &[DOCUMENT_SUBJECT])
                .next()
                .map(str::to_owned)
        })
        .filter(|id| DocumentId::try_new(id.clone()).is_ok())
}

// Why: what the row draws: a session this window lists, a conversation
// while Messages is admitted (the row then points at the thread instead of
// repeating the message), a document, an approval, or the feed itself.
pub(super) fn subject(
    notification: &Notification,
    (sessions, threads): (&SessionList, bool),
) -> Subject {
    if let Some(session) = listed_session(notification, sessions) {
        return Subject::Session(session);
    }
    if let Some(id) = ids(notification, &[CONVERSATION_SUBJECT])
        .next()
        .filter(|_| threads)
    {
        return Subject::Conversation(RowRef(id.to_owned()));
    }
    if let Some(id) = document(notification) {
        return Subject::Document(RowRef(id));
    }
    ids(notification, &APPROVAL_SUBJECTS)
        .next()
        .map_or(Subject::Feed, |id| Subject::Approval(RowRef(id.to_owned())))
}

fn decision_held(app: &LiveApp, id: &str) -> bool {
    governance::admitted(app)
        && app
            .governance
            .model(
                governance::admission(app),
                governance::line(app),
                Utc::now(),
            )
            .decisions
            .iter()
            .any(|d| d.id.0 == id)
}

// Why: each subject opens where this window keeps it, and only when its
// destination is admitted (a conversation in Messages); an approval is
// answered in its session, else read as the decision governance holds;
// anything else is the row's detail.
#[must_use]
pub fn lead(app: &LiveApp, notification: &Notification) -> Lead {
    let approval = ids(notification, &APPROVAL_SUBJECTS).next();
    if let Some(session) = listed_session(notification, &app.sessions) {
        return Lead::Session(session);
    }
    if let Some(id) = ids(notification, &[CONVERSATION_SUBJECT])
        .next()
        .filter(|_| members::admitted(app))
    {
        return Lead::Conversation(id.to_owned());
    }
    if let Some(id) = approval.filter(|id| decision_held(app, id)) {
        return Lead::Decision(id.to_owned());
    }
    if let Some(id) = document(notification).filter(|_| drive::admitted(app)) {
        return Lead::Document(id);
    }
    ids(notification, &[FACT_SUBJECT])
        .find(|id| BrainFactId::try_new(*id).is_ok())
        .filter(|_| brain::admitted(app))
        .map_or(Lead::Detail, |id| Lead::Fact(id.to_owned()))
}

// Why: the inbox as each of its pages draws it, its notices pointing at
// their thread while Messages is admitted.
#[must_use]
pub fn inbox_model(app: &LiveApp) -> InboxModel {
    let mut model = app.notices.model(
        (&app.sessions, members::admitted(app)),
        Utc::now(),
        Local::now().date_naive(),
    );
    model.locale = app.locale;
    model
}
