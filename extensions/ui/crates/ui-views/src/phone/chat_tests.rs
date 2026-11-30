//! The Chat binding: routes to its pages, where sending stands, home's
//! draft started and sent with a new conversation, and a state of a
//! conversation the person left dropped.

use systemprompt_mobile::{
    AgentName, ChatSendFault, ComposerSnapshot, ConversationSnapshot, Feature, FeatureFault,
    FeaturePhase, StreamPhase,
};
use systemprompt_ui_components::theme::rune::TextEdit;

use super::chat::{ChatAsk, ChatPage, page_of, past_route};
use super::chat_flow::{follow, receive};
use super::chat_model::composer_phase;
use super::{HostAction, PhoneSession, PhoneShell, Route};
use crate::composer::SendPhase;

fn snapshot() -> ConversationSnapshot {
    let Ok(agent) = AgentName::try_new("writer") else {
        panic!("the fixture's agent is a name");
    };
    ConversationSnapshot {
        phase: FeaturePhase::Empty,
        agent,
        context_id: None,
        events: Vec::new(),
        messages: Vec::new(),
        tools: Vec::new(),
        transcript: Vec::new(),
        held: Vec::new(),
        stream: StreamPhase::Idle,
        composer: ComposerSnapshot {
            text: String::new(),
            dictated: false,
            attachments: Vec::new(),
        },
        sent: Vec::new(),
        sending: false,
        send_fault: None,
        stopping: false,
        stopped: false,
        control_fault: None,
    }
}

fn shell() -> PhoneShell {
    let mut shell = PhoneShell::default();
    shell.set_session(PhoneSession {
        signed_in: true,
        admitted: vec![Feature::Chat],
        ..PhoneSession::default()
    });
    shell
}

fn chats(shell: &mut PhoneShell) -> Vec<ChatAsk> {
    shell
        .take_actions()
        .into_iter()
        .filter_map(|action| match action {
            HostAction::Chat(ask) => Some(ask),
            _ => None,
        })
        .collect()
}

#[test]
fn a_route_names_its_page() {
    assert_eq!(page_of(&Route::root("chat")), Some(ChatPage::Agents));
    assert_eq!(
        page_of(&past_route("ctx-1")),
        Some(ChatPage::Past("ctx-1".to_owned()))
    );
    assert_eq!(page_of(&Route::root("runs")), None);
}

#[test]
fn sending_stands_where_the_library_says() {
    let mut state = snapshot();
    assert_eq!(composer_phase(&state), SendPhase::Idle);
    state.stopping = true;
    assert_eq!(composer_phase(&state), SendPhase::Stopping);
    state.stopping = false;
    state.stopped = true;
    assert_eq!(composer_phase(&state), SendPhase::Stopped);
    state.send_fault = Some(ChatSendFault::Refused {
        fault: FeatureFault::PolicyDenied,
    });
    assert!(matches!(composer_phase(&state), SendPhase::Failed { .. }));
}

#[test]
fn homes_draft_starts_a_conversation_and_is_sent_with_it() {
    let mut shell = shell();
    shell.chat.chosen = Some("writer".to_owned());
    shell.home.composer.draft = TextEdit::new("Summarise my day");
    shell.open(Route {
        destination: "chat".to_owned(),
        page: Some("new".to_owned()),
    });
    follow(&mut shell);
    assert_eq!(
        chats(&mut shell),
        vec![
            ChatAsk::Start {
                agent: "writer".to_owned(),
                generation: 1,
            },
            ChatAsk::Send {
                text: "Summarise my day".to_owned(),
            },
        ]
    );
    assert!(shell.home.composer.draft.text.is_empty());
    follow(&mut shell);
    assert!(chats(&mut shell).is_empty());
}

#[test]
fn a_state_of_a_conversation_left_is_dropped() {
    let mut shell = shell();
    shell.chat.chosen = Some("writer".to_owned());
    shell.open(Route {
        destination: "chat".to_owned(),
        page: Some("new".to_owned()),
    });
    follow(&mut shell);
    let held = shell.chat.generation;
    receive(
        &mut shell,
        held.wrapping_add(1),
        snapshot(),
        std::time::SystemTime::UNIX_EPOCH,
    );
    assert!(shell.chat.snapshot.is_none());
    receive(
        &mut shell,
        held,
        snapshot(),
        std::time::SystemTime::UNIX_EPOCH,
    );
    assert!(shell.chat.snapshot.is_some());
}
