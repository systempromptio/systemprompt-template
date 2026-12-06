//! Where opening a notification leads in this window: its session, the
//! decision governance holds, its document, conversation or fact, else its
//! detail.

use chrono::Utc;
use systemprompt_device_members::notifications::Notification;
use systemprompt_identifiers::BrainFactId;
use systemprompt_ui_views::frame::work::DestinationView;

use super::super::super::LiveApp;
use super::super::{brain, drive, governance, refusal};
use super::{
    APPROVAL_SUBJECTS, CONVERSATION_SUBJECT, FACT_SUBJECT, Lead, document, ids, listed_session,
};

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
// destination is admitted; an approval is answered in its session, else
// read as the decision governance holds; anything else is the row's detail.
#[must_use]
pub fn lead(app: &LiveApp, notification: &Notification) -> Lead {
    let approval = ids(notification, &APPROVAL_SUBJECTS).next();
    if let Some(session) = listed_session(notification, &app.sessions) {
        return Lead::Session(session);
    }
    if let Some(id) = approval.filter(|id| decision_held(app, id)) {
        return Lead::Decision(id.to_owned());
    }
    if let Some(id) = document(notification).filter(|_| drive::admitted(app)) {
        return Lead::Document(id);
    }
    if let Some(id) = ids(notification, &[CONVERSATION_SUBJECT])
        .find(|id| !id.trim().is_empty())
        .filter(|_| refusal(app, DestinationView::Messages).is_none())
    {
        return Lead::Conversation(id.to_owned());
    }
    ids(notification, &[FACT_SUBJECT])
        .find(|id| BrainFactId::try_new(*id).is_ok())
        .filter(|_| brain::admitted(app))
        .map_or(Lead::Detail, |id| Lead::Fact(id.to_owned()))
}
