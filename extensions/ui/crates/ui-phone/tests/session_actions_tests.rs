// A conversation's own actions on the phone: the bar's control and a held
// row open its menu as a sheet, a rename is drawn at once and sent, the
// instance's answer settles or undoes it, a delete asks first and leaves
// the conversation it deleted, and the pages draw at both size classes.

use systemprompt_identifiers::AgentName;
use systemprompt_mobile::{
    ChatHistorySnapshot, ConversationChange, ConversationStatus, FeatureFault, FeaturePhase,
    PastConversation,
};
use systemprompt_ui_phone::bind::apply;
use systemprompt_ui_phone::components::theme::rune::TextEdit;
use systemprompt_ui_phone::live::Update;
use systemprompt_ui_phone::view::CONVERSATION_MENU_KEY;
use systemprompt_ui_phone::{Intent, PhoneState, Screen};
use systemprompt_ui_sections::conversation::SessionChange;

use crate::scenes;
use crate::support::{COMPACT, REGULAR, context, has, now, row_of, run, settle, tap};

fn history(title: &str, last_change: Option<ConversationChange>) -> ChatHistorySnapshot {
    ChatHistorySnapshot {
        phase: FeaturePhase::Content,
        agent: None,
        archived: false,
        changing: Vec::new(),
        last_change,
        conversations: vec![PastConversation {
            context_id: context(3),
            title: title.to_owned(),
            agent: AgentName::try_new("builder").expect("an agent name"),
            status: ConversationStatus::Completed,
            pending_approvals: 0,
            created_at: now(),
            updated_at: now(),
        }],
        has_more: false,
        refreshed_at: Some(now()),
    }
}

fn title(state: &PhoneState) -> Option<&str> {
    let row = state.conversation.sessions.row(&row_of(3))?;
    Some(row.title.as_str())
}

fn renaming() -> systemprompt_ui_phone::components::theme::rune::Runtime<PhoneState> {
    let mut rt = run(scenes::conversation(), COMPACT, false);
    tap(&mut rt, CONVERSATION_MENU_KEY);
    settle(&mut rt);
    assert!(
        has(&rt, "session-rename") && has(&rt, "session-archive") && has(&rt, "session-delete")
    );
    tap(&mut rt, "session-rename");
    settle(&mut rt);
    assert!(has(&rt, "rename-field") && !has(&rt, "session-rename"));
    assert_eq!(
        rt.state.conversation.rename.text,
        "Fix flaky reconnect in the event stream"
    );
    rt.update(|s, _| s.conversation.rename = TextEdit::new("Green build"));
    rt.frame(1.0 / 60.0);
    tap(&mut rt, "rename-save");
    settle(&mut rt);
    rt
}

#[test]
fn a_rename_from_the_bars_menu_is_drawn_at_once_sent_and_settled_by_the_instance() {
    let mut rt = renaming();
    assert_eq!(
        title(&rt.state),
        Some("Green build"),
        "drawn before the answer"
    );
    assert!(rt.state.sent.contains(&Intent::ChangeChat {
        id: context(3),
        change: SessionChange::Rename("Green build".to_owned()),
    }));
    assert!(!has(&rt, "rename-field"), "the sheet closes");
    let renamed = ConversationChange::Renamed {
        conversation: context(3),
    };
    rt.update(|s, _| apply(s, Update::History(history("Green build", Some(renamed)))));
    assert_eq!(rt.state.conversation.sessions.changing.len(), 0);
    assert_eq!(title(&rt.state), Some("Green build"));
}

#[test]
fn a_refused_rename_puts_the_title_back_and_says_why() {
    let mut rt = renaming();
    let refused = ConversationChange::Refused {
        conversation: context(3),
        fault: FeatureFault::CredentialRefused,
    };
    let before = "Fix flaky reconnect in the event stream";
    rt.update(|s, _| apply(s, Update::History(history(before, Some(refused)))));
    assert_eq!(rt.state.conversation.sessions.changing.len(), 0);
    assert_eq!(title(&rt.state), Some(before));
    let said = rt.state.announcements.last().cloned().unwrap_or_default();
    assert!(said.contains("Sign in again"), "{said}");
}

#[test]
fn a_delete_asks_first_and_leaves_the_conversation_it_deleted() {
    let mut rt = run(scenes::conversation(), COMPACT, false);
    tap(&mut rt, CONVERSATION_MENU_KEY);
    settle(&mut rt);
    tap(&mut rt, "session-delete");
    settle(&mut rt);
    assert!(has(&rt, "delete-conversation-confirm"), "the confirmation");
    assert!(
        rt.state
            .sent
            .iter()
            .all(|sent| !matches!(sent, Intent::ChangeChat { .. }))
    );
    tap(&mut rt, "delete-conversation-confirm");
    settle(&mut rt);
    assert!(rt.state.sent.contains(&Intent::ChangeChat {
        id: context(3),
        change: SessionChange::Delete,
    }));
    assert_eq!(rt.state.routes.top(), &Screen::Home);
    assert!(rt.state.conversation.open.is_none());
    assert_eq!(title(&rt.state), None, "the row is gone at once");
}

#[test]
fn back_closes_a_sheet_before_it_leaves_the_conversation() {
    let mut rt = run(scenes::conversation(), COMPACT, false);
    tap(&mut rt, CONVERSATION_MENU_KEY);
    settle(&mut rt);
    rt.update(|s, _| assert!(s.back()));
    settle(&mut rt);
    assert!(!has(&rt, "session-rename"));
    assert_eq!(rt.state.routes.top(), &Screen::Chat);
    rt.update(|s, _| assert!(s.back()));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Home);
    assert!(rt.state.conversation.open.is_none());
}

#[test]
fn a_message_menu_copies_and_offers_nothing_the_phone_does_not_serve() {
    let mut rt = run(scenes::message_sheet(), COMPACT, false);
    settle(&mut rt);
    assert!(has(&rt, "message-copy") && has(&rt, "message-select"));
    for withheld in ["message-retry", "message-edit", "message-revert"] {
        assert!(!has(&rt, withheld), "{withheld} has no control");
    }
    tap(&mut rt, "message-copy");
    settle(&mut rt);
    assert_eq!(rt.state.conversation.message_menu, None);
    assert!(!has(&rt, "message-copy"));
}

#[test]
fn the_jump_pill_is_drawn_only_while_the_reader_is_away_and_returns_them() {
    let rt = run(scenes::conversation(), COMPACT, false);
    assert!(!has(&rt, "jump-to-latest"));
    let mut rt = run(scenes::conversation_reading(), COMPACT, false);
    assert!(has(&rt, "jump-to-latest"));
    tap(&mut rt, "jump-to-latest");
    settle(&mut rt);
    assert!(!has(&rt, "jump-to-latest"));
}

#[test]
fn the_conversation_and_the_drawer_draw_at_regular() {
    let rt = run(scenes::conversation(), REGULAR, false);
    for key in ["line-0", "tools-1", "held-c9", "composer", "stop"] {
        assert!(has(&rt, key), "{key} at Regular");
    }
    let mut rt = run(scenes::drawer(), REGULAR, false);
    settle(&mut rt);
    assert!(has(&rt, "day-today") && has(&rt, &format!("session-{}", context(3))));
}
