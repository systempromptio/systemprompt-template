//! The inbox's presses and effects: a notice opened (its session in the
//! centre, anything else pushed on the working pane) or marked, Mark all
//! read, Retry, Load more and the opening applied to the live state, and
//! each effect carried out on the notifications extension's handle.

use systemprompt_harness::members::notifications::{Inbox, NotificationsHandle};
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::notifications::{NoticeMark, NotificationIntent, Subject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, work};
use super::notifications::{NoticeEffect, NoticeEvent, Retry, admitted, row_of, subject};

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

pub fn intent(app: &mut LiveApp, intent: NotificationIntent) {
    tracing::debug!(surface = "notifications", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        NotificationIntent::Open(row) => {
            let notice = app.notices.find(&row);
            // Why: a notice about nothing has nowhere to lead; pressing it
            // marks it read and the inbox stays.
            let plain = notice.is_some_and(|n| n.subjects.is_empty());
            let target = notice.map(|n| (subject(n, &app.sessions), n.title.clone()));
            match target {
                Some((Subject::Session(id), _)) => {
                    mark(app, &row);
                    app.select(id);
                },
                Some((Subject::Feed, _)) if plain => mark(app, &row),
                Some((Subject::Approval(_) | Subject::Document(_) | Subject::Feed, title)) => {
                    work::work(
                        app,
                        WorkIntent::Open(WorkSubject::Notice { id: row.0, title }),
                    );
                },
                None => {},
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
            Some(Retry::Older) => app.push(Effect::Notifications(NoticeEffect::LoadOlder)),
            None => {},
        },
        NotificationIntent::RetryOpening => retry_opening(app),
        NotificationIntent::CloseOpening => {
            app.notices.opening = None;
            work::leave_detail(app, |s| matches!(s, WorkSubject::Notice { .. }));
        },
        // Why: none is drawn: the load is never a refusal by policy (a
        // withheld feed says so in words, and the instance offers no route
        // to ask for access) and this host has no push banner.
        NotificationIntent::AskForAccess
        | NotificationIntent::AllowPush
        | NotificationIntent::OpenPushSettings
        | NotificationIntent::RegisterPush
        | NotificationIntent::RevokePush => {},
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
                self.notices.action_failed = Some(cause);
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
                result: result.map_err(|e| e.to_string()),
            }
        },
        NoticeEffect::LoadOlder => {
            NoticeEvent::Older(handle.load_older().await.map_err(|e| e.to_string()))
        },
    };
    Event::Notifications(heard)
}
