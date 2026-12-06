//! What a notification reads as: the feed as the section's rows, why it
//! cannot be read, the subject a row draws, and where opening it leads in
//! this window ([`Lead`]).

use chrono::{DateTime, Local, NaiveDate, Utc};
use systemprompt_device::view::SyncErrorKind;
use systemprompt_device_members::notifications::{
    FeedStatus, Notification, NotificationId, NotificationKind,
};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::{Ago, ago};
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_screens::build::sidebar::{DayBucket, SessionList, bucket};
use systemprompt_ui_sections::notifications::{
    Actor, Feed, FeedStanding, NoticeKind, NoticeSource, NoticesProblem, Provenance,
};
use systemprompt_ui_views::components::locale::Elapsed;
use systemprompt_ui_views::notifications::{InboxModel, Notice, NoticeDay, Subject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;

const SESSION_SUBJECTS: [&str; 2] = ["session", "run"];
const APPROVAL_SUBJECTS: [&str; 2] = ["approval", "call"];
const DOCUMENT_SUBJECT: &str = "document";
const FACT_SUBJECT: &str = "brain_fact";
const CONVERSATION_SUBJECT: &str = "msg_conversation";

/// Where opening a notification leads.
///
/// The session in the centre, a document, fact or decision in the working pane,
/// a conversation's thread in Messages, or, for a subject this window has no
/// page for, the inbox row's own detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lead {
    Session(SessionId),
    Conversation(String),
    Document(String),
    Fact(String),
    Decision(String),
    Detail,
}

pub(super) const fn failing(kind: SyncErrorKind) -> NoticesProblem {
    match kind {
        SyncErrorKind::Unreachable => NoticesProblem::Unreachable,
        SyncErrorKind::RateLimited => NoticesProblem::RateLimited,
        SyncErrorKind::Refused | SyncErrorKind::HostNotEnabledForUser => NoticesProblem::Declined,
        SyncErrorKind::HostWithheld => NoticesProblem::HostWithheld,
        SyncErrorKind::KeyChanged
        | SyncErrorKind::BadSignature
        | SyncErrorKind::Stale
        | SyncErrorKind::Invalid
        | SyncErrorKind::Insecure
        | SyncErrorKind::Service => NoticesProblem::Unreadable,
    }
}

// Why: the section counts an age in the kit's units; core's reading keeps
// days whole however many, so nothing is rounded to weeks on the way.
fn elapsed(ago: Ago) -> Elapsed {
    match ago {
        Ago::JustNow => Elapsed::Now,
        Ago::Minutes(n) => Elapsed::Minutes(u64::from(n)),
        Ago::Hours(n) => Elapsed::Hours(u64::from(n)),
        Ago::Days(n) => Elapsed::Days(u64::from(n)),
    }
}

const fn day(bucket: DayBucket) -> NoticeDay {
    match bucket {
        DayBucket::Today => NoticeDay::Today,
        DayBucket::Yesterday => NoticeDay::Yesterday,
        DayBucket::PreviousWeek => NoticeDay::PreviousWeek,
        DayBucket::PreviousMonth => NoticeDay::PreviousMonth,
        DayBucket::Older => NoticeDay::Older,
    }
}

fn standing(status: FeedStatus, fresh: Option<DateTime<Utc>>, now: DateTime<Utc>) -> FeedStanding {
    match status {
        FeedStatus::Withheld => FeedStanding::Closed(NoticesProblem::Disabled),
        FeedStatus::NotServed => FeedStanding::Closed(NoticesProblem::NotServed),
        FeedStatus::Connecting => FeedStanding::Connecting,
        FeedStatus::Live { .. } => FeedStanding::Live,
        FeedStatus::Failing { kind, .. } => FeedStanding::Failing {
            problem: failing(kind),
            since: fresh.map(|at| elapsed(ago(at, now))),
        },
    }
}

// Why: the inbox the extension holds as the section's feed; `None` before
// the extension has published one.
pub(super) fn feed(app: &LiveApp, now: DateTime<Utc>, today: NaiveDate) -> Option<Feed> {
    let inbox = app.notices.inbox.as_ref()?;
    let notices = inbox
        .items()
        .iter()
        .map(|n| Notice {
            id: row_of(&n.id),
            title: n.title.clone(),
            body: n.body.clone(),
            day: day(bucket(
                today,
                n.created_at.with_timezone(&Local).date_naive(),
            )),
            ago: elapsed(ago(n.created_at, now)),
            unread: n.read_at.is_none(),
            subject: subject(n, &app.sessions),
            from: provenance(n),
        })
        .collect();
    Some(Feed {
        notices,
        unread: inbox.unread().count,
        capped: inbox.unread().capped,
        more: inbox.older_cursor().is_some(),
        standing: standing(inbox.status(), app.notices.fresh, now),
    })
}

fn kind_of(kind: &str) -> NoticeKind {
    match kind {
        NotificationKind::SHARED => NoticeKind::Shared,
        NotificationKind::MENTIONED => NoticeKind::Mentioned,
        NotificationKind::STREAM_PUBLISHED => NoticeKind::Published,
        NotificationKind::ISSUE_REPORTED => NoticeKind::IssueReported,
        NotificationKind::ISSUE_STATUS_CHANGED => NoticeKind::IssueChanged,
        _ => NoticeKind::Other,
    }
}

// Why: the part of the app a notice comes from, by what it is about first
// and its kind's family second.
fn source_of(notification: &Notification) -> NoticeSource {
    let about = |prefix: &str| {
        notification
            .subjects
            .iter()
            .any(|s| s.kind.starts_with(prefix))
    };
    let kind = notification.kind.as_str();
    if kind.starts_with("document.") || about(DOCUMENT_SUBJECT) {
        NoticeSource::Drive
    } else if about("msg_") || kind.starts_with("stream.") || kind.starts_with("message") {
        NoticeSource::Messages
    } else if about("brain") || kind.starts_with("brain.") {
        NoticeSource::Brain
    } else if about("schedule") || kind.starts_with("schedule") {
        NoticeSource::Scheduled
    } else {
        NoticeSource::System
    }
}

// Why: "victor-peris" reads as "Victor Peris".
fn humane(handle: &str) -> String {
    handle
        .split(['-', '_', '.'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect::<String>()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// Why: the feed carries the actor's user id, not a display name, and the
// instance writes the actor's handle as the title's first word; that word is
// the best name this window has until the feed names the actor.
fn actor_of(notification: &Notification) -> Actor {
    let first = notification
        .title
        .split_whitespace()
        .next()
        .filter(|_| notification.title.split_whitespace().nth(1).is_some());
    let name = first.map_or_else(|| humane(notification.actor.as_str()), humane);
    Actor {
        key: notification.actor.as_str().to_owned(),
        name,
        agent: notification.actor_is_agent || notification.via_agent.is_some(),
    }
}

// Why: inside a group a notice is named by what it is about: a shared
// file's name, else its body, else its title.
fn item_of(notification: &Notification) -> String {
    let title = notification.title.trim();
    if let Some((_, rest)) = title.split_once(" shared ") {
        let rest = rest.trim();
        if !rest.is_empty() {
            return rest.to_owned();
        }
    }
    let body = notification.body.trim();
    let said = if body.is_empty() { title } else { body };
    said.to_owned()
}

pub(super) fn provenance(notification: &Notification) -> Provenance {
    Provenance {
        kind: kind_of(notification.kind.as_str()),
        actor: Some(actor_of(notification)),
        source: source_of(notification),
        item: item_of(notification),
        coalesce: u32::try_from(notification.coalesce_count)
            .unwrap_or(1)
            .max(1),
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

// Why: what the row draws: a session this window lists, a document, an
// approval, or the feed itself.
pub(super) fn subject(notification: &Notification, sessions: &SessionList) -> Subject {
    if let Some(session) = listed_session(notification, sessions) {
        return Subject::Session(RowRef(session.to_string()));
    }
    if let Some(id) = document(notification) {
        return Subject::Document(RowRef(id));
    }
    ids(notification, &APPROVAL_SUBJECTS)
        .next()
        .map_or(Subject::Feed, |id| Subject::Approval(RowRef(id.to_owned())))
}

#[path = "notice_lead.rs"]
mod lead_of;
pub use lead_of::lead;

// Why: the inbox as each of its pages draws it, from the section.
#[must_use]
pub fn inbox_model(app: &LiveApp) -> InboxModel {
    app.notifications.inbox()
}
