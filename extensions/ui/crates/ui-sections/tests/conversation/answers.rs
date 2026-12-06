// What the host heard back: the list under a change in flight, the open
// transcript read again, and each refusal where the page shows it.

use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::conversation::lines::{Heard, fold};
use systemprompt_ui_sections::conversation::model::{Day, Line, ToolCall, ToolStanding};
use systemprompt_ui_sections::conversation::sessions::SessionsHeard;
use systemprompt_ui_sections::conversation::transcript::{TranscriptLoad, Turn};
use systemprompt_ui_sections::conversation::{
    ConversationAnswer as A, ConversationAsked, ConversationIntent as I, ConversationProblem,
    ConversationRequest as R, Feel, PassingWord,
};

use super::{Fake, at, chat, mine, reply, ticket_of, transcript};

fn heard(rows: Vec<systemprompt_ui_sections::conversation::model::SessionRow>) -> A {
    A::Sessions(Box::new(SessionsHeard {
        rows,
        archived: false,
        more: true,
    }))
}

fn open() -> Fake {
    let mut fake = Fake::read(vec![chat("a", "Fix the build", Day::Today)]);
    fake.press(I::OpenSession(at("a")));
    fake
}

#[test]
fn a_read_under_a_change_in_flight_keeps_showing_the_change() {
    let mut fake = Fake::read(vec![
        chat("a", "Fix the build", Day::Today),
        chat("b", "Sidebar titles", Day::Today),
    ]);
    let asked = fake.press(I::Archive(at("a")));
    let ticket = ticket_of(&asked[0]).expect("a ticket");
    fake.press(I::StartRename(at("b")));
    fake.state.rename = TextEdit::new("Titles");
    fake.press(I::CommitRename);
    fake.hear(heard(vec![
        chat("a", "Fix the build", Day::Today),
        chat("b", "Sidebar titles", Day::Today),
    ]));
    assert_eq!(fake.titles(), ["Titles"]);
    assert!(fake.state.sessions.more);
    assert_eq!(fake.hear(A::Changed(ticket)), [R::ReadSessions]);
    assert!(!fake.state.sessions.is_changing(&at("a")));
}

#[test]
fn a_stage_open_on_a_row_the_list_dropped_closes() {
    let mut fake = Fake::read(vec![chat("a", "Fix the build", Day::Today)]);
    fake.press(I::AskDelete(at("a")));
    fake.hear(heard(Vec::new()));
    assert_eq!(fake.state.deleting, None);
}

#[test]
fn the_first_read_lands_whole_and_later_lines_enter() {
    let mut fake = open();
    fake.hear(A::Transcript(Box::new(transcript(
        "a",
        vec![mine("Fix the build"), reply("Fixed.", true)],
    ))));
    let shown = fake.state.open.as_ref().expect("open");
    assert_eq!(
        (shown.settled, shown.heading().as_str()),
        (2, "Fix the build")
    );
    fake.hear(A::Transcript(Box::new(transcript(
        "a",
        vec![mine("Fix the build"), reply("Fixed.", true), mine("Thanks")],
    ))));
    assert_eq!(fake.state.open.as_ref().map(|o| o.settled), Some(2));
}

#[test]
fn a_late_read_of_another_conversation_changes_nothing() {
    let mut fake = open();
    fake.hear(A::Transcript(Box::new(transcript(
        "z",
        vec![mine("Other")],
    ))));
    let shown = fake.state.open.as_ref().expect("open");
    assert_eq!(shown.conversation, Some(at("a")));
    assert_eq!(shown.load, TranscriptLoad::Loading);
    fake.press(I::NewChat);
    fake.hear(A::Transcript(Box::new(transcript("a", vec![mine("Late")]))));
    assert!(fake.state.open.is_none());
}

#[test]
fn a_send_the_host_took_clears_the_draft_and_a_refused_one_keeps_it() {
    let mut fake = Fake::read(Vec::new());
    fake.state.draft = TextEdit::new("Fix the build");
    fake.press(I::Send);
    let mut named = transcript("n", vec![mine("Fix the build")]);
    named.sent = 1;
    named.turn = Turn::Streaming;
    fake.hear(A::Transcript(Box::new(named)));
    assert_eq!(fake.state.draft.text, "");
    assert_eq!(
        fake.state
            .open
            .as_ref()
            .and_then(|o| o.conversation.clone()),
        Some(at("n"))
    );

    let mut fake = open();
    fake.state.draft = TextEdit::new("Again");
    fake.press(I::Send);
    fake.state.take_feels();
    fake.hear(A::Refused {
        asked: ConversationAsked::Send,
        problem: ConversationProblem::Unreachable,
    });
    let shown = fake.state.open.as_ref().expect("open");
    assert_eq!(shown.turn, Turn::Idle);
    assert_eq!(shown.send_failed, Some(ConversationProblem::Unreachable));
    assert_eq!(fake.state.draft.text, "Again");
    assert_eq!(fake.state.take_feels(), [Feel::Refused]);
    assert_eq!(fake.press(I::RetrySend), [R::RetrySend]);
    assert_eq!(
        fake.state.open.as_ref().map(|o| o.turn),
        Some(Turn::Sending)
    );
}

#[test]
fn a_refused_stop_keeps_streaming_and_says_why() {
    let mut fake = open();
    fake.state.open.as_mut().expect("open").turn = Turn::Streaming;
    fake.press(I::Stop);
    fake.hear(A::Refused {
        asked: ConversationAsked::Stop,
        problem: ConversationProblem::Said("The session has ended.".to_owned()),
    });
    assert_eq!(
        fake.state.open.as_ref().map(|o| o.turn),
        Some(Turn::Streaming)
    );
    assert!(matches!(
        fake.state.take_notice(),
        Some(PassingWord::Refused(_))
    ));
}

#[test]
fn a_refused_read_is_kept_for_the_list_and_for_the_page() {
    let mut fake = open();
    fake.hear(A::Refused {
        asked: ConversationAsked::Sessions,
        problem: ConversationProblem::Unreachable,
    });
    assert_eq!(
        fake.state.sessions.read_failed,
        Some(ConversationProblem::Unreachable)
    );
    fake.hear(A::Refused {
        asked: ConversationAsked::Open,
        problem: ConversationProblem::Gone,
    });
    assert_eq!(
        fake.state.open.as_ref().map(|o| o.load.clone()),
        Some(TranscriptLoad::Failed {
            cause: "This conversation is gone.".to_owned()
        })
    );
}

#[test]
fn an_agent_no_longer_listed_is_no_longer_picked() {
    let mut fake = Fake::read(Vec::new());
    fake.press(I::PickAgent("builder".to_owned()));
    assert_eq!(fake.state.agent.as_deref(), Some("builder"));
    fake.hear(A::Agents(vec![super::agent("writer")]));
    assert_eq!(fake.state.agent, None);
    assert_eq!(
        fake.state.starting_agent().map(|a| a.name.as_str()),
        Some("writer")
    );
}

#[test]
fn consecutive_tool_calls_fold_into_one_line() {
    let call = |name: &str| {
        Heard::Tool(ToolCall {
            name: name.to_owned(),
            detail: String::new(),
            standing: ToolStanding::Done,
        })
    };
    let lines = fold([
        Heard::Mine {
            text: "Why?".to_owned(),
            at: None,
        },
        call("read"),
        call("grep"),
        Heard::Reply {
            text: "Because.".to_owned(),
            complete: true,
        },
        call("edit"),
    ]);
    let shape: Vec<usize> = lines
        .iter()
        .map(|line| match line {
            Line::Tools(calls) => calls.len(),
            _ => 0,
        })
        .collect();
    assert_eq!(shape, [0, 2, 0, 1]);
    assert_eq!(lines[1].text(), None);
    assert_eq!(lines[3 - 1].text(), Some("Because."));
}
