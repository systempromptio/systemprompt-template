use chrono::{DateTime, Utc};
use systemprompt_harness::members::notifications::{Inbox, Notification};
use systemprompt_models::notifications::NotificationPage;

const WHEN: &str = "2026-01-01T00:00:00Z";
const ACTOR: &str = "2f6e8d4a-91b3-4c5e-8f07-6a1d3b9e2c45";

pub(super) fn fed(n: u32, read: bool) -> Notification {
    serde_json::from_value(serde_json::json!({
        "id": format!("00000000-0000-4000-8000-{n:012x}"),
        "recipient": "8b1d6f0e-2c4a-4f7e-9a51-3d2e6c7b9f10",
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
        "read_at": read.then_some(WHEN),
        "escalated_from": null,
        "escalation_note": null,
        "held_until": null,
        "delivery_state": "delivered",
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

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
