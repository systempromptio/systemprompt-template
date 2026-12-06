//! The desktop as Notifications' host: the window lends the section's
//! state, and each request is carried out on the notifications extension or
//! in the window's own pages. The window follows the feed for its whole
//! life, so a watch asks nothing; this host has no push and no policy to
//! ask access of, and says so.

use systemprompt_ui_sections::notifications::{
    MarkScope, NoticesProblem, NotificationsAnswer, NotificationsAsked, NotificationsCapability,
    NotificationsPort, NotificationsRequest, NotificationsState, PushAsk, answer,
};
use systemprompt_ui_views::frame::work::{DestinationView, WorkIntent, WorkSubject};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp, work};
use super::notice_intents::open_notice;
use super::notifications::NoticeEffect;

fn push(app: &mut LiveApp, effect: NoticeEffect) {
    app.push(Effect::Notifications(effect));
}

fn refuse(app: &mut LiveApp, asked: NotificationsAsked, problem: NoticesProblem) {
    answer(app, NotificationsAnswer::Refused { asked, problem });
}

const fn withheld(ask: PushAsk) -> NoticesProblem {
    NoticesProblem::Withheld {
        capability: match ask {
            PushAsk::Settings => NotificationsCapability::PushSettings,
            PushAsk::Allow | PushAsk::Register | PushAsk::Revoke => NotificationsCapability::Push,
        },
    }
}

// Why: one notice's mark names the id the extension holds it under; a row
// the inbox does not hold has nothing left to mark.
fn mark(app: &mut LiveApp, scope: MarkScope) {
    let effect = match &scope {
        MarkScope::All => Some(NoticeEffect::Mark {
            row: None,
            ids: Vec::new(),
        }),
        MarkScope::One(row) => app.notices.find(row).map(|n| NoticeEffect::Mark {
            row: Some(row.clone()),
            ids: vec![n.id.clone()],
        }),
    };
    match effect {
        Some(effect) => push(app, effect),
        None => answer(app, NotificationsAnswer::Marked(scope)),
    }
}

// Why: a notice the inbox holds opens where its subject lives; one it does
// not hold opens its row's detail, which says so.
fn open(app: &mut LiveApp, row: RowRef) {
    match app.notices.find(&row).cloned() {
        Some(notice) => open_notice(app, &row, &notice),
        None => work::work(
            app,
            WorkIntent::Open(WorkSubject::Notice {
                id: row.0,
                title: DestinationView::Inbox.name_in(app.locale).to_owned(),
            }),
        ),
    }
}

impl NotificationsPort for LiveApp {
    fn notifications(&mut self) -> &mut NotificationsState {
        &mut self.notifications
    }

    fn request(&mut self, request: NotificationsRequest) {
        match request {
            NotificationsRequest::Read => push(self, NoticeEffect::Refresh),
            NotificationsRequest::Watch => {},
            NotificationsRequest::Older => push(self, NoticeEffect::LoadOlder),
            NotificationsRequest::Mark(scope) => mark(self, scope),
            NotificationsRequest::Open(row) => open(self, row),
            NotificationsRequest::Reference(reference) => {
                super::super::members::messages::open_reference(self, &reference);
            },
            NotificationsRequest::Close => {
                work::leave_detail(self, |s| matches!(s, WorkSubject::Notice { .. }));
            },
            NotificationsRequest::AskAccess => refuse(
                self,
                NotificationsAsked::Access,
                NoticesProblem::Withheld {
                    capability: NotificationsCapability::Access,
                },
            ),
            NotificationsRequest::Push(ask) => {
                refuse(self, NotificationsAsked::Push(ask), withheld(ask))
            },
        }
    }
}
