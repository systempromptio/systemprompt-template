//! Notifications as a destination: the inbox page, drawn from the
//! notifications extension's inbox (core polls the instance's feed), with
//! marks sent to the instance and drawn in flight until it answers. Listed
//! in the sidebar once the instance's manifest admits the extension, with
//! the unread count; disabled with its reason when the manifest leaves it
//! out; absent while no manifest has said.
//!
//! This host has no push, so no push banner is drawn, and no notification is
//! opened by its id, so no opening is drawn either. A notification about a
//! session this window lists opens that session; any other is marked read
//! where it stands.

use chrono::{DateTime, Local, NaiveDate, Utc};
use systemprompt_device::view::SyncErrorKind;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_harness::client::screen::governance::{Ago, ago};
use systemprompt_harness::client::screen::sidebar::{SessionList, bucket};
use systemprompt_harness::members::notifications::{
    FeedStatus, Inbox, Notification, NotificationId, NotificationsHandle,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::El;
use systemprompt_ui_views::frame::{Destination, SizeClass, admission_reason};
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::notifications::{
    InboxModel, Notice, NoticeMark, NotificationIntent, Subject, inbox,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, Page};

pub const ID: &str = "notifications";
const LABEL: &str = "Notifications";
const NOT_SERVED: &str = "This instance has no notifications feed.";
const WITHHELD: &str = "Notifications are not enabled for this device.";
const SESSION_SUBJECTS: [&str; 2] = ["session", "run"];

/// What the inbox asks the services to do.
#[derive(Debug, Clone)]
pub enum NoticeEffect {
    Refresh,
    // Why: `row` names the one notice a mark is for; `None` is Mark all read.
    Mark { row: Option<RowRef>, ids: Vec<NotificationId> },
    LoadOlder,
}

/// What comes back: the inbox as the extension holds it, and the
/// instance's word on a mark or a page of older notices.
#[derive(Debug, Clone)]
pub enum NoticeEvent {
    Inbox(Inbox),
    Marked { row: Option<RowRef>, result: Result<(), String> },
    Older(Result<(), String>),
}

/// The mark Retry sends again: one notice's, or Mark all read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Retry {
    One(RowRef),
    All,
}

/// The inbox as this window holds it.
#[derive(Debug, Clone, Default)]
pub struct Notices {
    pub inbox: Option<Inbox>,
    pub marks: Vec<(RowRef, NoticeMark)>,
    pub action_failed: Option<String>,
    // Why: the last mark the instance refused, sent again by Retry.
    pub retry: Option<Retry>,
    // Why: when the feed last answered, for the stale line after a failure.
    pub fresh: Option<DateTime<Utc>>,
}

fn failing_words(kind: SyncErrorKind) -> &'static str {
    match kind {
        SyncErrorKind::Unreachable => "The instance cannot be reached.",
        SyncErrorKind::RateLimited => "The instance asked this device to wait before reading again.",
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

fn row_of(id: &NotificationId) -> RowRef {
    RowRef(id.as_str().to_owned())
}

// Why: an instance's session or run is opened here only when it is one of
// the sessions this window lists; anything else stays in the feed.
fn subject(notification: &Notification, sessions: &SessionList) -> Subject {
    notification
        .subjects
        .iter()
        .filter(|s| SESSION_SUBJECTS.contains(&s.kind.as_str()))
        .find_map(|s| SessionId::parse(&s.id).ok().filter(|id| sessions.contains(id)))
        .map_or(Subject::Feed, Subject::Session)
}

impl Notices {
    #[must_use]
    pub fn mark(&self, row: &RowRef) -> NoticeMark {
        self.marks
            .iter()
            .find(|(r, _)| r == row)
            .map_or(NoticeMark::Settled, |(_, mark)| *mark)
    }

    fn set_mark(&mut self, row: &RowRef, mark: NoticeMark) {
        self.marks.retain(|(r, _)| r != row);
        if mark != NoticeMark::Settled {
            self.marks.push((row.clone(), mark));
        }
    }

    fn find(&self, row: &RowRef) -> Option<&Notification> {
        self.inbox.as_ref()?.items().iter().find(|n| n.id.as_str() == row.0)
    }

    #[must_use]
    pub fn unread(&self) -> u64 {
        self.inbox.as_ref().map_or(0, |inbox| inbox.unread().count)
    }

    #[must_use]
    pub fn load(&self, now: DateTime<Utc>) -> PageLoad {
        let Some(inbox) = &self.inbox else {
            return PageLoad::Loading;
        };
        let empty = inbox.items().is_empty();
        match inbox.status() {
            FeedStatus::Withheld => PageLoad::Failed { cause: WITHHELD.to_owned() },
            FeedStatus::Connecting => PageLoad::Loading,
            FeedStatus::NotServed => PageLoad::Failed { cause: NOT_SERVED.to_owned() },
            FeedStatus::Live { .. } if empty => PageLoad::Empty,
            FeedStatus::Live { .. } => PageLoad::Ready,
            FeedStatus::Failing { kind, .. } if empty => PageLoad::Failed {
                cause: failing_words(kind).to_owned(),
            },
            FeedStatus::Failing { kind, .. } => PageLoad::Stale {
                since: self.fresh.map_or(Ago::JustNow, |at| ago(at, now)),
                cause: failing_words(kind).to_owned(),
            },
        }
    }

    /// The inbox page's model, newest first, each row under its day.
    #[must_use]
    pub fn model(&self, sessions: &SessionList, now: DateTime<Utc>, today: NaiveDate) -> InboxModel {
        let Some(inbox) = &self.inbox else {
            return InboxModel::default();
        };
        let notices = inbox
            .items()
            .iter()
            .map(|n| Notice {
                id: row_of(&n.id),
                title: n.title.clone(),
                body: n.body.clone(),
                day: bucket(today, n.created_at.with_timezone(&Local).date_naive()),
                ago: ago(n.created_at, now),
                unread: n.read_at.is_none(),
                subject: subject(n, sessions),
            })
            .collect();
        let unread = inbox.unread();
        InboxModel {
            load: self.load(now),
            notices,
            unread: unread.count,
            capped: unread.capped,
            more: inbox.older_cursor().is_some(),
            marks: self.marks.clone(),
            action_failed: self.action_failed.clone(),
            push: None,
            opening: None,
        }
    }

    // Why: a mark leaves the row drawn read at once; a later inbox that
    // holds it read settles it.
    fn heard_inbox(&mut self, inbox: Inbox) {
        if let FeedStatus::Live { refreshed_at } = inbox.status() {
            self.fresh = Some(refreshed_at);
        }
        self.marks.retain(|(row, mark)| {
            *mark != NoticeMark::Marking
                || inbox
                    .items()
                    .iter()
                    .any(|n| n.id.as_str() == row.0 && n.read_at.is_none())
        });
        self.inbox = Some(inbox);
    }

    fn marked(&mut self, row: Option<RowRef>, result: Result<(), String>) {
        let marking: Vec<RowRef> = match &row {
            Some(r) => vec![r.clone()],
            None => self
                .marks
                .iter()
                .filter(|(_, m)| *m == NoticeMark::Marking)
                .map(|(r, _)| r.clone())
                .collect(),
        };
        match result {
            Ok(()) => {
                for r in &marking {
                    self.set_mark(r, NoticeMark::Settled);
                }
                self.action_failed = None;
                self.retry = None;
            },
            Err(cause) => {
                for r in &marking {
                    self.set_mark(r, NoticeMark::Refused);
                }
                self.action_failed = Some(cause);
                self.retry = Some(row.map_or(Retry::All, Retry::One));
            },
        }
    }
}

/// The sidebar's entry: enabled with the unread count once the manifest
/// admits notifications, disabled with its reason when the manifest leaves
/// them out, absent while no manifest has said.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    let listed = app.admissions.enabled.as_ref()?;
    let admitted = listed.iter().any(|id| id == ID);
    let admission = if admitted {
        DestinationAdmission::Admitted
    } else {
        DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted)
    };
    let unread = app.notices.unread();
    Some(Destination {
        id: ID.to_owned(),
        label: LABEL.to_owned(),
        icon: &kit_glyphs::INBOX,
        count: (admitted && unread > 0).then_some(unread),
        selected: is_open(app),
        unavailable: admission_reason(admission),
    })
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    entry(app).is_some_and(|d| d.unavailable.is_none())
}

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
}

/// The inbox page while it is the page under the strip.
#[must_use]
pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    if !is_open(app) {
        return None;
    }
    let now = Utc::now();
    let model = app.notices.model(&app.sessions, now, Local::now().date_naive());
    Some(inbox(t, &model, size, intent))
}

// Why: the page opens on the inbox as last held and asks the feed for what
// is new.
pub fn open(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    app.page = Page::Destination(ID.to_owned());
    app.push(Effect::Notifications(NoticeEffect::Refresh));
}

fn mark(app: &mut LiveApp, row: &RowRef) {
    let Some(id) = app.notices.find(row).filter(|n| n.read_at.is_none()).map(|n| n.id.clone()) else {
        return;
    };
    if app.notices.mark(row) == NoticeMark::Marking {
        return;
    }
    app.notices.set_mark(row, NoticeMark::Marking);
    app.push(Effect::Notifications(NoticeEffect::Mark {
        row: Some(row.clone()),
        ids: vec![id],
    }));
}

fn mark_all(app: &mut LiveApp) {
    let unread: Vec<RowRef> = app
        .notices
        .inbox
        .iter()
        .flat_map(Inbox::items)
        .filter(|n| n.read_at.is_none())
        .map(|n| row_of(&n.id))
        .collect();
    if unread.is_empty() {
        return;
    }
    for row in &unread {
        app.notices.set_mark(row, NoticeMark::Marking);
    }
    app.push(Effect::Notifications(NoticeEffect::Mark {
        row: None,
        ids: Vec::new(),
    }));
}

pub fn intent(app: &mut LiveApp, intent: NotificationIntent) {
    tracing::debug!(surface = "notifications", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        NotificationIntent::Open(row) => {
            let target = app.notices.find(&row).map(|n| subject(n, &app.sessions));
            mark(app, &row);
            if let Some(Subject::Session(id)) = target {
                app.select(id);
            }
        },
        NotificationIntent::MarkRead(row) => mark(app, &row),
        NotificationIntent::MarkAllRead => mark_all(app),
        NotificationIntent::Refresh => app.push(Effect::Notifications(NoticeEffect::Refresh)),
        NotificationIntent::LoadMore => app.push(Effect::Notifications(NoticeEffect::LoadOlder)),
        NotificationIntent::RetryMark => match app.notices.retry.take() {
            Some(Retry::One(row)) => {
                app.notices.set_mark(&row, NoticeMark::Settled);
                mark(app, &row);
            },
            Some(Retry::All) => mark_all(app),
            None => {},
        },
        // Why: none is drawn: the load is never a refusal by policy (a
        // withheld feed says so in words), this host has no push banner, and
        // no notification is opened by its id.
        NotificationIntent::AskForAccess
        | NotificationIntent::AllowPush
        | NotificationIntent::OpenPushSettings
        | NotificationIntent::RegisterPush
        | NotificationIntent::RevokePush
        | NotificationIntent::RetryOpening
        | NotificationIntent::CloseOpening => {},
    }
}

impl LiveApp {
    pub(in super::super) fn on_notices(&mut self, event: NoticeEvent) {
        match event {
            NoticeEvent::Inbox(inbox) => self.notices.heard_inbox(inbox),
            NoticeEvent::Marked { row, result } => self.notices.marked(row, result),
            NoticeEvent::Older(Ok(())) => {},
            NoticeEvent::Older(Err(cause)) => {
                tracing::warn!(%cause, "older notifications could not be read");
            },
        }
    }
}

/// Carries out one inbox effect on the extension's handle.
pub async fn run(handle: NotificationsHandle, effect: NoticeEffect) -> Event {
    let heard = match effect {
        NoticeEffect::Refresh => {
            handle.refresh();
            NoticeEvent::Inbox(handle.snapshot())
        },
        NoticeEffect::Mark { row, ids } => {
            let result = if row.is_some() {
                handle.mark_read(ids).await
            } else {
                handle.mark_all_read().await
            };
            NoticeEvent::Marked {
                row,
                result: result.map_err(|e| e.to_string()),
            }
        },
        NoticeEffect::LoadOlder => NoticeEvent::Older(handle.load_older().await.map_err(|e| e.to_string())),
    };
    Event::Notifications(heard)
}
