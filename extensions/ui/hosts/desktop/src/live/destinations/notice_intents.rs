//! The inbox's presses, answers and effects:
//!
//! a press handed to the section, a notice opened where this window keeps its
//! subject (its session in the centre, its document, fact or decision in the
//! working pane, else its row's detail), what the notifications extension
//! answered handed back to the section, and each effect carried out on the
//! extension's handle.

use std::sync::Arc;

use chrono::{Local, Utc};
use systemprompt_device_members::notifications::{Notification, NotificationsHandle};
use systemprompt_harness::client::screen::brain::FactDetail;
use systemprompt_identifiers::BrainFactId;
use systemprompt_messaging_wire::ConversationId;
use systemprompt_ui_sections::notifications::{
    MarkScope, NoticesProblem, NotificationsAnswer, NotificationsAsked, Stay, answer, dispatch,
    enter,
};
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::notifications::NotificationIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::error::LiveError;
use super::super::{Effect, Event, LiveApp, members, work};
use super::brain::BrainEffect;
use super::notice_rows::{Lead, feed, lead};
use super::notifications::{NoticeEffect, NoticeEvent, admitted};

// Why: the section's rows are this window's reading of the inbox: their
// ages, and their subjects by the sessions it lists, as of now.
pub(super) fn hear_feed(app: &mut LiveApp) {
    if let Some(feed) = feed(app, Utc::now(), Local::now().date_naive()) {
        answer(app, NotificationsAnswer::Feed(Box::new(feed)));
    }
}

// Why: the inbox shows as last held and asks the feed for what is new.
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    hear_feed(app);
    enter(app, app.locale);
}

// Why: a notice the pane shows is marked read and stays on its own detail,
// which says where it leads; one about nothing is its row alone.
pub fn show(app: &mut LiveApp, row: &RowRef) {
    let plain = app.notices.find(row).is_none_or(|n| n.subjects.is_empty());
    dispatch(app, NotificationIntent::MarkRead(row.clone()));
    let stay = if plain { Stay::Plain } else { Stay::Elsewhere };
    answer(
        app,
        NotificationsAnswer::Stays {
            row: row.clone(),
            stay,
        },
    );
}

// Why: a notice opens its subject where this window keeps it (the section
// has marked it read on the way): its session in the centre, its conversation's
// thread in Messages, a document, fact or decision in the working pane; one
// with no page here opens its row's detail.
pub(in super::super) fn open_notice(app: &mut LiveApp, row: &RowRef, notice: &Notification) {
    let title = notice.title.clone();
    let subject = match lead(app, notice) {
        Lead::Session(id) => {
            app.select(id);
            return;
        },
        Lead::Conversation(id) => {
            members::messages::open_conversation(app, ConversationId::new(id));
            return;
        },
        Lead::Fact(id) => {
            open_fact(app, id, title);
            return;
        },
        Lead::Document(id) => WorkSubject::Document { id, title },
        Lead::Decision(id) => WorkSubject::Decision { id, title },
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
    let listed = crate::live::destinations::brain::fact_id(&RowRef(id.clone())).is_some();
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
    dispatch(app, intent);
}

fn said(cause: &LiveError) -> NoticesProblem {
    NoticesProblem::Failed(Arc::new(cause.clone()))
}

impl LiveApp {
    pub(in super::super) fn on_notices(&mut self, event: NoticeEvent) {
        let heard = match event {
            NoticeEvent::Inbox(inbox) => {
                let known = self.known_notices();
                self.notices.heard(inbox);
                hear_feed(self);
                self.toast_arrivals(known);
                return;
            },
            NoticeEvent::Marked { row, result } => {
                let scope = row.map_or(MarkScope::All, MarkScope::One);
                match result {
                    Ok(()) => NotificationsAnswer::Marked(scope),
                    Err(cause) => NotificationsAnswer::Refused {
                        asked: NotificationsAsked::Mark(scope),
                        problem: said(&cause),
                    },
                }
            },
            NoticeEvent::Older(Ok(())) => NotificationsAnswer::Older,
            NoticeEvent::Older(Err(cause)) => NotificationsAnswer::Refused {
                asked: NotificationsAsked::Older,
                problem: said(&cause),
            },
        };
        answer(self, heard);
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
