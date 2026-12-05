//! The desktop speaks the phone model's JSON field for field.

use serde_json::json;
use systemprompt_harness::members::remote::wire::{
    DeskAnswer, DeskEvent, DeskRefusal, DeskReply, PhoneOp,
};
use systemprompt_identifiers::engine::{IdClock, PermissionId, SessionId};

#[test]
fn a_phone_request_reads_by_its_op() {
    let clock = IdClock::new();
    let session = SessionId::mint(&clock);
    let permission = PermissionId::mint(&clock);
    let prompt: PhoneOp = serde_json::from_value(json!({
        "op": "prompt",
        "session_id": session.as_str(),
        "text": "Summarise the release notes",
    }))
    .unwrap();
    assert_eq!(
        prompt,
        PhoneOp::Prompt {
            session_id: session,
            text: "Summarise the release notes".to_owned(),
        }
    );
    let decide: PhoneOp = serde_json::from_value(json!({
        "op": "decide",
        "permission_id": permission.as_str(),
        "reply": "always",
    }))
    .unwrap();
    assert_eq!(
        decide,
        PhoneOp::Decide {
            permission_id: permission,
            reply: DeskReply::Always,
        }
    );
    assert_eq!(
        serde_json::from_value::<PhoneOp>(json!({"op": "sync"})).unwrap(),
        PhoneOp::Sync
    );
    assert!(serde_json::from_value::<PhoneOp>(json!({"op": "shell", "command": "ls"})).is_err());
}

#[test]
fn answers_and_events_carry_their_tags() {
    assert_eq!(
        serde_json::to_value(DeskAnswer::Done).unwrap(),
        json!({"outcome": "done"})
    );
    assert_eq!(
        serde_json::to_value(DeskAnswer::Refused {
            reason: DeskRefusal::UnknownSession,
        })
        .unwrap(),
        json!({"outcome": "refused", "reason": "unknown_session"})
    );
    let named = DeskEvent::DesktopNamed {
        name: "Studio".to_owned(),
    };
    assert_eq!(
        named.line(),
        b"{\"type\":\"desktop_named\",\"name\":\"Studio\"}\n"
    );
    assert_eq!(DeskEvent::Reset.line(), b"{\"type\":\"reset\"}\n");
}
