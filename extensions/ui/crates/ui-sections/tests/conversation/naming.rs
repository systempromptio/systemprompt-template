// The names a conversation and its agent go by where the instance gave none.

use systemprompt_ui_sections::conversation::ConversationAnswer as A;
use systemprompt_ui_sections::conversation::model::Day;
use systemprompt_ui_sections::conversation::naming::{
    Heading, agent_display, heading, title_from_prompt, unnamed,
};

use systemprompt_ui_sections::conversation::ConversationIntent as I;
use systemprompt_ui_sections::conversation::model::SessionRow;
use systemprompt_ui_sections::conversation::sessions::SessionsHeard;

use super::{Fake, at, chat, mine, reply, transcript};

fn heard(rows: Vec<SessionRow>) -> A {
    A::Sessions(Box::new(SessionsHeard {
        rows,
        archived: false,
        more: false,
    }))
}

#[test]
fn an_agent_identifier_reads_as_a_name() {
    assert_eq!(agent_display("developer_agent"), "Developer Agent");
    assert_eq!(agent_display("associate-agent"), "Associate Agent");
    assert_eq!(agent_display("builder"), "Builder");
    assert_eq!(agent_display("Research Lead"), "Research Lead");
    assert_eq!(agent_display("__"), "");
}

#[test]
fn a_title_is_the_first_line_asked_cut_at_a_word() {
    assert_eq!(
        title_from_prompt("  What is 17\tplus 25?\nReply with only the number."),
        Some("What is 17 plus 25?".to_owned())
    );
    assert_eq!(title_from_prompt(" \n\t"), None);
    let long = "Summarise every open ticket in the support queue and group them by team";
    let cut = title_from_prompt(long).expect("a title");
    assert_eq!(cut, "Summarise every open ticket in the support\u{2026}");
    assert!(cut.chars().count() <= 48);
    let word = "x".repeat(80);
    let cut = title_from_prompt(&word).expect("a title");
    assert_eq!(cut.chars().count(), 48);
    assert!(cut.ends_with('\u{2026}'));
}

#[test]
fn a_session_with_no_title_of_its_own_is_headed_by_its_agent_once() {
    assert!(unnamed("", "writer") && unnamed(" writer ", "writer"));
    assert!(!unnamed("Fix the build", "writer"));
    let named = Heading {
        title: "Fix the build".to_owned(),
        agent: Some("Site Builder".to_owned()),
    };
    assert_eq!(heading("Fix the build", "site_builder"), named);
    let bare = Heading {
        title: "Site Builder".to_owned(),
        agent: None,
    };
    assert_eq!(heading("", "site_builder"), bare);
    assert_eq!(heading("site_builder", "site_builder"), bare);
}

#[test]
fn an_unnamed_conversation_takes_its_title_from_what_was_first_asked() {
    let mut fake = Fake::read(vec![chat("a", "builder", Day::Today)]);
    fake.press(I::OpenSession(at("a")));
    let lines = vec![
        mine("Fix the build\nand tell me why"),
        reply("Fixed.", true),
    ];
    let mut read = transcript("a", lines);
    read.title = "builder".to_owned();
    fake.hear(A::Transcript(Box::new(read)));
    let open = fake.state.open.as_ref().expect("open");
    assert_eq!(open.heading(), "Fix the build");
    assert_eq!(fake.titles(), ["Fix the build"]);
    // A later read still lists it unnamed; the row keeps the title.
    fake.hear(heard(vec![chat("a", "builder", Day::Today)]));
    assert_eq!(fake.titles(), ["Fix the build"]);
    // A title the instance gives wins.
    fake.hear(heard(vec![chat("a", "Green build", Day::Today)]));
    assert_eq!(fake.titles(), ["Green build"]);
}
