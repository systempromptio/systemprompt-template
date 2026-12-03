//! The inbox's presses and effects:
//!
//! a notice opened (its session in the centre, its document, fact or decision
//! in the working pane, else its row's detail) or marked, Mark all read, Retry,
//! Load more and the opening applied to the live state, and each effect carried
//! out on the notifications extension's handle.

use systemprompt_harness::client::screen::brain::FactDetail;
use systemprompt_harness::members::notifications::{Inbox, Notification, NotificationsHandle};
use systemprompt_identifiers::BrainFactId;
use systemprompt_messaging_wire::ConversationId;
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};
use systemprompt_ui_views::notifications::{NoticeMark, NotificationIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::error::LiveError;
use super::super::{Effect, Event, LiveApp, members, work};
use super::brain::BrainEffect;
use super::notice_rows::{Lead, lead};
use super::notifications::{NoticeEffect, NoticeEvent, Retry, admitted, row_of};

// Why: the inbox shows as last held and asks the feed for what is new.
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    app.notices.opening = None;
    app.push(Effect::Notifications(NoticeEffect::Refresh));
}

fn mark(app: &mut LiveApp, row: &RowRef) {
    let Some(id) = app
        .notices
        .find(row)
        .filter(|n| n.read_at.is_none())
        .map(|n| n.id.clone())
    else {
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

// Why: a notice the pane shows is marked read and opened, which says
// where it leads.
pub fn show(app: &mut LiveApp, row: &RowRef) {
    mark(app, row);
    app.notices.opening = Some(row.clone());
}

// Why: the opening page's Retry sends its notice's refused mark again.
fn retry_opening(app: &mut LiveApp) {
    let Some(row) = app.notices.opening.clone() else {
        return;
    };
    if app.notices.mark(&row) != NoticeMark::Refused {
        return;
    }
    app.notices.set_mark(&row, NoticeMark::Settled);
    app.notices.retry = None;
    mark(app, &row);
}

// Why: a notice opens its subject where this window keeps it, marked read
// on the way: its session in the centre, a document, fact or decision in
// the working pane, its conversation's thread in Messages; one with no page
// here opens its row's detail.
pub fn open_notice(app: &mut LiveApp, row: &RowRef, notice: &Notification) {
    let title = notice.title.clone();
    let subject = match lead(app, notice) {
        Lead::Session(id) => {
            mark(app, row);
            app.select(id);
            return;
        },
        Lead::Fact(id) => {
            mark(app, row);
            open_fact(app, id, title);
            return;
        },
        Lead::Document(id) => {
            mark(app, row);
            WorkSubject::Document { id, title }
        },
        Lead::Decision(id) => {
            mark(app, row);
            WorkSubject::Decision { id, title }
        },
        Lead::Conversation(id) => {
            mark(app, row);
            members::messages::open_conversation(app, ConversationId::new(id));
            return;
        },
        Lead::Detail => WorkSubject::Notice {
            id: row.0.clone(),
            title,
        },
    };
    work::work(app, WorkIntent::Open(subject));
}

// Why: a fact the Brain's listing does not hold yet is read by its id, so
// the pane shows it rather than an empty detail.
fn open_fact(app: &mut LiveApp, id: String, title: String) {
    let listed = app.brain.fact_id(&RowRef(id.clone())).is_some();
    work::work(
        app,
        WorkIntent::Open(WorkSubject::Fact {
            id: id.clone(),
            title,
        }),
    );
    if !listed && let Ok(fact) = BrainFactId::try_new(id) {
        app.brain.detail = Some(FactDetail::loading(fact.clone()));
        app.push(Effect::Brain(BrainEffect::Fact(fact)));
    }
}

pub fn intent(app: &mut LiveApp, intent: NotificationIntent) {
    tracing::debug!(surface = "notifications", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        NotificationIntent::Open(row) => match app.notices.find(&row).cloned() {
            Some(notice) => open_notice(app, &row, &notice),
            None => work::work(
                app,
                WorkIntent::Open(WorkSubject::Notice {
                    id: row.0,
                    title: DestinationView::Inbox.name_in(app.locale).to_owned(),
                }),
            ),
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
            Some(Retry::Older) => app.push(Effect::Notifications(NoticeEffect::LoadOlder)),
            None => {},
        },
        NotificationIntent::RetryOpening => retry_opening(app),
        NotificationIntent::OpenReference(reference) => {
            members::messages::open_reference(app, reference);
        },
        NotificationIntent::CloseOpening => {
            app.notices.opening = None;
            work::leave_detail(app, |s| matches!(s, WorkSubject::Notice { .. }));
        },
        // Why: this host draws none of these: its feed is never refused by
        // policy (a withheld feed says so in words), it has no push banner,
        // and the inbox's key table offers none, so only a phone raises them.
        NotificationIntent::AskForAccess
        | NotificationIntent::AllowPush
        | NotificationIntent::OpenPushSettings
        | NotificationIntent::RegisterPush
        | NotificationIntent::RevokePush => {
            tracing::warn!(
                surface = "notifications",
                "a phone's push press reached the desktop"
            );
        },
    }
}

impl LiveApp {
    pub(in super::super) fn on_notices(&mut self, event: NoticeEvent) {
        match event {
            NoticeEvent::Inbox(inbox) => {
                let known = self.known_notices();
                self.notices.heard_inbox(inbox);
                self.toast_arrivals(known);
            },
            NoticeEvent::Marked { row, result } => self.notices.marked(row, result),
            NoticeEvent::Older(Ok(())) => {
                if self.notices.retry == Some(Retry::Older) {
                    self.notices.retry = None;
                    self.notices.action_failed = None;
                }
            },
            NoticeEvent::Older(Err(cause)) => {
                self.notices.action_failed = Some(cause.to_string());
                self.notices.retry = Some(Retry::Older);
            },
        }
    }
}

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
                result: result.map_err(LiveError::from),
            }
        },
        NoticeEffect::LoadOlder => {
            NoticeEvent::Older(handle.load_older().await.map_err(LiveError::from))
        },
    };
    Event::Notifications(heard)
}
