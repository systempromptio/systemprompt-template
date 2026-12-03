//! Notifications as a destination: the inbox page, drawn from the notifications
//! extension's inbox (core polls the instance's feed), with marks sent to the
//! instance and drawn in flight until it answers.
//!
//! Listed in the sidebar once the instance's manifest admits the extension,
//! with the unread count; disabled with its reason when the manifest leaves it
//! out; absent while no manifest has said.
//!
//! The section (`systemprompt_ui_sections::notifications`) holds the inbox's
//! state and moves it; this window is its host (`notice_port`), and keeps
//! beside it only the extension's inbox. This host has no push, so no push
//! banner is drawn. The inbox is drawn in the working pane (`work::view`). A
//! notification about a session this window lists opens that session in the
//! centre; any other is pushed on the pane over the inbox, which marks it
//! read and says this window offers nothing for it to lead to.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::screen::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_harness::members::notifications::{
    FeedStatus, Inbox, Notification, NotificationId,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::frame::{Destination, admission_reason_in};
use systemprompt_ui_views::transcript::RowRef;

use super::super::error::LiveError;
use super::super::{LiveApp, work};
pub use super::notice_intents::{intent, read, run, show};

pub const ID: &str = "notifications";
const LABEL: &str = "Notifications";

/// What the inbox asks the services to do.
#[derive(Debug, Clone)]
pub enum NoticeEffect {
    Refresh,
    // Why: `row` names the one notice a mark is for; `None` is Mark all read.
    Mark {
        row: Option<RowRef>,
        ids: Vec<NotificationId>,
    },
    LoadOlder,
}

/// What comes back: the inbox as the extension holds it, and the
/// instance's word on a mark or a page of older notices.
#[derive(Debug, Clone)]
pub enum NoticeEvent {
    Inbox(Inbox),
    Marked {
        row: Option<RowRef>,
        result: Result<(), LiveError>,
    },
    Older(Result<(), LiveError>),
}

/// What this window holds of the feed beside the section: the inbox as the
/// extension last published it, for a notice's subjects and its ids.
#[derive(Debug, Clone, Default)]
pub struct Notices {
    pub inbox: Option<Inbox>,
    // Why: when the feed last answered, for the stale line after a failure.
    pub fresh: Option<DateTime<Utc>>,
}

impl Notices {
    pub(super) fn find(&self, row: &RowRef) -> Option<&Notification> {
        self.inbox
            .as_ref()?
            .items()
            .iter()
            .find(|n| n.id.as_str() == row.0)
    }

    pub(super) fn heard(&mut self, inbox: Inbox) {
        if let FeedStatus::Live { refreshed_at } = inbox.status() {
            self.fresh = Some(refreshed_at);
        }
        self.inbox = Some(inbox);
    }
}

// Why: The sidebar's entry: enabled with the unread count once the manifest
// admits notifications, disabled with its reason when the manifest leaves
// them out, absent while no manifest has said.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    let admission = admission(app);
    if admission == DestinationAdmission::Unstated {
        return None;
    }
    let admitted = admission == DestinationAdmission::Admitted;
    let unread = app.notifications.unread();
    Some(Destination {
        id: ID.to_owned(),
        label: LABEL.to_owned(),
        icon: &kit_glyphs::INBOX,
        count: (admitted && unread > 0).then_some(unread),
        selected: is_open(app),
        unavailable: admission_reason_in(admission, app.locale),
    })
}

// Why: the manifest alone admits notifications; unstated until it says.
#[must_use]
pub fn admission(app: &LiveApp) -> DestinationAdmission {
    match app.admissions.enabled.as_ref() {
        None => DestinationAdmission::Unstated,
        Some(listed) if listed.iter().any(|id| id == ID) => DestinationAdmission::Admitted,
        Some(_) => DestinationAdmission::NotAdmitted(NotAdmittedReason::ExtensionNotAdmitted),
    }
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    admission(app) == DestinationAdmission::Admitted
}

// Why: the inbox shows in the working pane, its list or a notice.
#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    work::shows(app, DestinationView::Inbox)
}
