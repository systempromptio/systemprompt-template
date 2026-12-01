//! The inbox's presses and effects: a notice opened or marked, Mark all
//! read, Retry and Load more applied to the live state, and each effect
//! carried out on the notifications extension's handle.

use systemprompt_harness::members::notifications::{Inbox, NotificationsHandle};
use systemprompt_ui_views::notifications::{NoticeMark, NotificationIntent, Subject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, Page};
use super::notifications::{ID, NoticeEffect, NoticeEvent, Retry, admitted, row_of, subject};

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
            NoticeEvent::Inbox(inbox) => {
                let known = self.known_notices();
                self.notices.heard_inbox(inbox);
                self.toast_arrivals(known);
            },
            NoticeEvent::Marked { row, result } => self.notices.marked(row, result),
            NoticeEvent::Older(Ok(())) => {},
            NoticeEvent::Older(Err(cause)) => {
                tracing::warn!(%cause, "older notifications could not be read");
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
        NoticeEffect::LoadOlder => NoticeEvent::Older(handle.load_older().await.map_err(|e| e.to_string())),
    };
    Event::Notifications(heard)
}
