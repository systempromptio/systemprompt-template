//! The live tour's inbox states: the inbox opened in the working pane with
//! two unread notices, with the same two read, and empty. The feed's page
//! is fed through the live reducer as the extension would deliver it.

use chrono::{DateTime, Utc};
use serde_json::json;
use systemprompt_harness::members::notifications::{Inbox, Notification};
use systemprompt_models::notifications::NotificationPage;
use systemprompt_ui_desktop::live::destinations::notifications::{self, NoticeEvent};
use systemprompt_ui_desktop::live::{Event, LiveApp, work};
use systemprompt_ui_views::frame::work::DestinationView;

use super::states::decode;
use super::{Observed, SceneError, settled, signed_in};

const WHEN: &str = "2026-01-01T00:00:00Z";
const RECIPIENT: &str = "8b1d6f0e-2c4a-4f7e-9a51-3d2e6c7b9f10";
const ACTOR: &str = "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45";

// Why: one notice of the feed, numbered so each id is distinct.
pub(super) fn notice(n: u32, read: bool) -> Result<Notification, SceneError> {
    let read_at = read.then_some(WHEN);
    decode(json!({
        "id": format!("00000000-0000-4000-8000-{n:012x}"),
        "recipient": RECIPIENT,
        "kind": "document.comment.mentioned",
        "stream": null,
        "actor": ACTOR,
        "actor_is_agent": false,
        "via_agent": null,
        "subjects": [],
        "attention": "silent",
        "attention_reason": "sender",
        "action": {
            "prompt": "Open the comment",
            "open_url": null,
            "kind": "document.comment.mentioned",
            "actor": ACTOR
        },
        "title": format!("Priya mentioned you ({n})"),
        "body": "The launch moved to Thursday.",
        "coalesce_count": 1,
        "first_event_at": WHEN,
        "last_event_at": WHEN,
        "created_at": WHEN,
        "read_at": read_at,
        "escalated_from": null,
        "escalation_note": null,
        "held_until": null,
        "delivery_state": "delivered",
    }))
}

// Why: the inbox as the extension holds it after one page of the feed.
pub(super) fn inbox_of(notices: Vec<Notification>) -> Inbox {
    let unread = notices.iter().filter(|n| n.read_at.is_none()).count();
    let page = NotificationPage {
        notifications: notices,
        next_cursor: None,
        unread: i64::try_from(unread).unwrap_or(i64::MAX),
        unread_capped: false,
    };
    let at =
        DateTime::parse_from_rfc3339(WHEN).map_or_else(|_| Utc::now(), |t| t.with_timezone(&Utc));
    Inbox::from_page(page, at)
}

fn inbox_with(o: &Observed, notices: Vec<Notification>) -> Result<LiveApp, SceneError> {
    let mut app = signed_in(o)?;
    work::open_destination(&mut app, DestinationView::Inbox);
    if !notifications::is_open(&app) {
        return Err(SceneError::NotAdmitted(notifications::ID));
    }
    app.on(Event::Notifications(NoticeEvent::Inbox(inbox_of(notices))));
    Ok(settled(app))
}

pub(super) fn inbox_unread(o: &Observed) -> Result<LiveApp, SceneError> {
    inbox_with(o, vec![notice(1, false)?, notice(2, false)?])
}

pub(super) fn inbox_read(o: &Observed) -> Result<LiveApp, SceneError> {
    inbox_with(o, vec![notice(1, true)?, notice(2, true)?])
}

pub(super) fn inbox_empty(o: &Observed) -> Result<LiveApp, SceneError> {
    inbox_with(o, Vec::new())
}
