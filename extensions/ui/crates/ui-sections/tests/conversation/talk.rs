// The open conversation: a send (which starts one when nothing is open), a
// stop, the composer's sheets and one message's menu.

use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::conversation::model::{Day, Mention, MentionKind};
use systemprompt_ui_sections::conversation::transcript::Turn;
use systemprompt_ui_sections::conversation::{
    ComposerSheet, ConversationAnswer, ConversationCapability, ConversationIntent as I,
    ConversationProblem, ConversationRequest as R, Feel, Follow, MessageAct, PassingWord, Serves,
};

use super::{Fake, agent, at, chat, mine, reply, transcript};

fn talking() -> Fake {
    let mut fake = Fake::read(vec![chat("a", "Fix the build", Day::Today)]);
    fake.press(I::OpenSession(at("a")));
    fake.hear(ConversationAnswer::Transcript(Box::new(transcript(
        "a",
        vec![mine("Fix the build"), reply("Fixed.", true)],
    ))));
    fake
}

#[test]
fn the_first_send_starts_a_conversation_with_the_picked_agent_then_sends() {
    let mut fake = Fake::read(Vec::new());
    fake.hear(ConversationAnswer::Agents(vec![
        agent("builder"),
        agent("writer"),
    ]));
    assert_eq!(fake.press(I::Send), [], "an empty draft sends nothing");
    fake.state.draft = TextEdit::new("  Draft the notes ");
    fake.press(I::OpenAgents);
    assert_eq!(fake.state.sheet, Some(ComposerSheet::Agents));
    fake.press(I::PickAgent("writer".to_owned()));
    assert_eq!(fake.state.sheet, None);
    assert_eq!(
        fake.press(I::Send),
        [
            R::Start {
                agent: "writer".to_owned()
            },
            R::Send {
                text: "Draft the notes".to_owned()
            }
        ]
    );
    let open = fake.state.open.as_ref().expect("a conversation");
    assert_eq!((open.agent.as_str(), open.turn), ("writer", Turn::Sending));
    assert_eq!(
        fake.state.draft.text, "  Draft the notes ",
        "kept until taken"
    );
    assert_eq!(fake.state.take_feels(), [Feel::Commit]);
    assert_eq!(fake.press(I::Send), [], "one send at a time");
}

#[test]
fn a_send_with_no_agent_is_refused_in_words() {
    let mut fake = Fake::default();
    fake.state.draft = TextEdit::new("Hello");
    assert_eq!(fake.press(I::Send), []);
    assert_eq!(
        fake.state.take_notice(),
        Some(PassingWord::Refused(ConversationProblem::NoAgent))
    );
    assert!(fake.state.open.is_none());
}

#[test]
fn stop_is_sent_once_while_a_reply_streams() {
    let mut fake = talking();
    assert_eq!(fake.press(I::Stop), [], "nothing streams");
    fake.state.open.as_mut().expect("open").turn = Turn::Streaming;
    assert_eq!(fake.press(I::Stop), [R::Stop]);
    assert_eq!(
        fake.state.open.as_ref().map(|o| o.turn),
        Some(Turn::Stopping)
    );
    assert_eq!(fake.state.take_feels(), [Feel::Stop]);
    assert_eq!(fake.press(I::Stop), []);
}

#[test]
fn a_new_chat_closes_what_is_open_and_tells_the_host() {
    let mut fake = talking();
    fake.press(I::ToggleTools(1));
    assert_eq!(fake.press(I::NewChat), [R::Leave]);
    assert!(fake.state.open.is_none() && fake.state.tools_open.is_empty());
}

#[test]
fn tool_calls_disclose_and_fold_by_their_line() {
    let mut fake = talking();
    fake.press(I::ToggleTools(1));
    fake.press(I::ToggleTools(3));
    assert_eq!(fake.state.tools_open, [1, 3]);
    fake.press(I::ToggleTools(1));
    assert_eq!(fake.state.tools_open, [3]);
}

#[test]
fn scrolling_up_stops_following_until_the_reader_returns() {
    let mut fake = talking();
    fake.press(I::ScrolledAway);
    assert_eq!(fake.state.follow, Follow::Reading { unseen: false });
    fake.hear(ConversationAnswer::Transcript(Box::new(transcript(
        "a",
        vec![
            mine("Fix the build"),
            reply("Fixed.", true),
            reply("And", false),
        ],
    ))));
    assert_eq!(fake.state.follow, Follow::Reading { unseen: true });
    fake.press(I::JumpToLatest);
    assert_eq!(fake.state.follow, Follow::Latest);
}

#[test]
fn a_suggestion_becomes_the_draft() {
    let mut fake = Fake::read(Vec::new());
    fake.press(I::Suggest("Summarise this week".to_owned()));
    assert_eq!(fake.state.draft.text, "Summarise this week");
}

#[test]
fn a_mention_is_searched_for_and_joins_the_draft() {
    let mut fake = talking();
    fake.state.draft = TextEdit::new("See");
    assert_eq!(
        fake.press(I::OpenMentions),
        [R::SearchMentions {
            query: String::new()
        }]
    );
    fake.hear(ConversationAnswer::Mentions(vec![Mention {
        id: at("d1"),
        kind: MentionKind::Document,
        label: "Roadmap".to_owned(),
        detail: "Drive".to_owned(),
    }]));
    fake.press(I::PickMention(at("d1")));
    assert_eq!(fake.state.draft.text, "See @Roadmap ");
    assert_eq!(fake.state.sheet, None);
}

#[test]
fn what_a_host_withholds_is_never_asked_of_it() {
    let mut fake = talking();
    fake.state.serves = Serves::all_but(&[
        ConversationCapability::Mentions,
        ConversationCapability::Attachments,
        ConversationCapability::Retry,
        ConversationCapability::EditResend,
        ConversationCapability::Revert,
    ]);
    for intent in [
        I::OpenMentions,
        I::Attach,
        I::Retry(1),
        I::EditResend(0),
        I::Revert(0),
    ] {
        assert_eq!(fake.press(intent.clone()), [], "{intent:?}");
        assert!(
            matches!(
                fake.state.take_notice(),
                Some(PassingWord::Refused(ConversationProblem::Withheld { .. }))
            ),
            "{intent:?}"
        );
    }
    assert_eq!(fake.state.sheet, None);
}

#[test]
fn a_messages_menu_copies_selects_and_asks_what_the_host_serves() {
    let mut fake = talking();
    fake.press(I::OpenMessageMenu(1));
    assert_eq!(fake.state.message_menu, Some(1));
    assert_eq!(fake.state.take_feels(), [Feel::Snap]);
    assert_eq!(
        fake.press(I::Copy(1)),
        [R::Copy {
            text: "Fixed.".to_owned()
        }]
    );
    assert_eq!(fake.state.message_menu, None);
    assert_eq!(fake.state.take_notice(), Some(PassingWord::Copied));
    fake.press(I::SelectText(0));
    assert_eq!(fake.state.selecting, Some(0));
    fake.press(I::CloseSelect);
    assert_eq!(fake.state.selecting, None);
    assert_eq!(
        fake.press(I::Retry(1)),
        [R::Message {
            act: MessageAct::Retry,
            line: 1
        }]
    );
    fake.press(I::OpenMessageMenu(9));
    assert_eq!(fake.state.message_menu, None, "no such line");
}
