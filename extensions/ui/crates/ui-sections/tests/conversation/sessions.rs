// The session list: grouping and search, opening, and every change drawn at
// once and put back when the host refuses it.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::conversation::model::{Day, SessionKind};
use systemprompt_ui_sections::conversation::transcript::Transcript;
use systemprompt_ui_sections::conversation::{
    ConversationCapability, ConversationIntent as I, ConversationProblem, ConversationRequest as R,
    Feel, PassingWord, Serves, SessionChange, enter,
};

use super::{Fake, at, chat, ticket_of};

fn three() -> Fake {
    Fake::read(vec![
        chat("a", "Fix the build", Day::Today),
        chat("b", "Sidebar titles", Day::Today),
        chat("c", "Migrate the loader", Day::Earlier),
    ])
}

fn change(asked: &[R]) -> (&str, &SessionChange) {
    match asked.last() {
        Some(R::Change { row, change, .. }) => (row.as_str(), change),
        other => panic!("a change was expected, not {other:?}"),
    }
}

#[test]
fn entering_reads_the_list_and_starts_one_watch() {
    let mut fake = Fake::default();
    enter(&mut fake, Locale::Fr);
    assert_eq!(std::mem::take(&mut fake.asked), [R::ReadSessions, R::Watch]);
    assert_eq!(fake.state.locale, Locale::Fr);
    enter(&mut fake, Locale::Fr);
    assert_eq!(fake.asked, [R::ReadSessions]);
}

#[test]
fn rows_are_grouped_by_day_in_order_and_narrowed_by_a_search() {
    let fake = three();
    let groups = fake.state.sessions.grouped("");
    let days: Vec<(Day, usize)> = groups.iter().map(|(d, rows)| (*d, rows.len())).collect();
    assert_eq!(days, [(Day::Today, 2), (Day::Earlier, 1)]);
    let found = fake.state.sessions.grouped("  SIDEBAR ");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1[0].id, at("b"));
    assert_eq!(fake.state.sessions.grouped("nothing").len(), 0);
    assert_eq!(fake.state.sessions.matching("builder").len(), 3);
}

#[test]
fn opening_a_conversation_shows_it_at_once_and_asks_the_host() {
    let mut fake = three();
    fake.state.search = TextEdit::new("fix");
    assert_eq!(fake.press(I::OpenSession(at("a"))), [R::Open(at("a"))]);
    let open = fake.state.open.as_ref().expect("a transcript");
    assert_eq!(open.conversation, Some(at("a")));
    assert_eq!(
        (open.agent.as_str(), open.heading().as_str()),
        ("builder", "Fix the build")
    );
    assert_eq!(fake.state.search.text, "");
    assert_eq!(fake.press(I::OpenSession(at("nowhere"))), []);
}

#[test]
fn a_runs_row_opens_the_hosts_page_and_no_transcript() {
    let mut run = chat("r", "Nightly", Day::Today);
    run.kind = SessionKind::Run;
    let mut fake = Fake::read(vec![run]);
    assert_eq!(fake.press(I::OpenSession(at("r"))), [R::Open(at("r"))]);
    assert!(fake.state.open.is_none());
    assert_eq!(fake.press(I::OpenMenu(at("r"))), []);
    assert_eq!(fake.state.menu, None);
}

#[test]
fn a_rename_is_drawn_at_once_and_sent_trimmed() {
    let mut fake = three();
    fake.press(I::OpenSession(at("a")));
    fake.press(I::OpenMenu(at("a")));
    assert_eq!(fake.state.menu, Some(at("a")));
    assert_eq!(fake.state.take_feels(), [Feel::Snap]);
    fake.press(I::StartRename(at("a")));
    assert_eq!(fake.state.menu, None);
    assert_eq!(fake.state.renaming, Some(at("a")));
    assert_eq!(fake.state.rename.text, "Fix the build");
    fake.state.rename = TextEdit::new("  Green build  ");
    let asked = fake.press(I::CommitRename);
    assert_eq!(
        change(&asked),
        ("a", &SessionChange::Rename("Green build".to_owned()))
    );
    assert_eq!(fake.titles()[0], "Green build");
    assert_eq!(
        fake.state.open.as_ref().map(Transcript::heading).as_deref(),
        Some("Green build")
    );
    assert!(fake.state.sessions.is_changing(&at("a")));
    assert_eq!(fake.press(I::Archive(at("a"))), [], "one change at a time");
}

#[test]
fn an_empty_or_unchanged_title_sends_nothing() {
    let mut fake = three();
    fake.press(I::StartRename(at("a")));
    assert_eq!(fake.press(I::CommitRename), []);
    fake.press(I::StartRename(at("a")));
    fake.state.rename = TextEdit::new("   ");
    assert_eq!(fake.press(I::CommitRename), []);
    fake.press(I::StartRename(at("a")));
    assert_eq!(fake.press(I::CancelRename), []);
    assert!(fake.state.renaming.is_none());
}

#[test]
fn archiving_the_open_conversation_removes_its_row_and_leaves_it() {
    let mut fake = three();
    fake.press(I::OpenSession(at("b")));
    let asked = fake.press(I::Archive(at("b")));
    assert_eq!(asked[0], R::Leave);
    assert_eq!(change(&asked), ("b", &SessionChange::Archive));
    assert_eq!(fake.titles(), ["Fix the build", "Migrate the loader"]);
    assert!(fake.state.open.is_none());
}

#[test]
fn a_delete_asks_once_more_before_it_is_sent() {
    let mut fake = three();
    assert_eq!(fake.press(I::AskDelete(at("c"))), []);
    assert_eq!(fake.state.deleting, Some(at("c")));
    assert_eq!(fake.press(I::CancelDelete), []);
    assert_eq!(fake.press(I::ConfirmDelete), [], "nothing waits");
    fake.press(I::AskDelete(at("c")));
    let asked = fake.press(I::ConfirmDelete);
    assert_eq!(change(&asked), ("c", &SessionChange::Delete));
    assert_eq!(fake.titles().len(), 2);
}

#[test]
fn a_refused_change_puts_the_list_back_with_the_reason() {
    let mut fake = three();
    fake.refuses = Some(ConversationProblem::Unreachable);
    let asked = fake.press(I::Archive(at("b")));
    assert!(ticket_of(&asked[0]).is_some());
    assert_eq!(
        fake.titles(),
        ["Fix the build", "Sidebar titles", "Migrate the loader"]
    );
    assert_eq!(
        fake.state.take_notice(),
        Some(PassingWord::Refused(ConversationProblem::Unreachable))
    );
    assert_eq!(fake.state.take_feels(), [Feel::Commit, Feel::Refused]);
    fake.press(I::StartRename(at("a")));
    fake.state.rename = TextEdit::new("Other");
    fake.press(I::CommitRename);
    assert_eq!(fake.titles()[0], "Fix the build");
    assert!(!fake.state.sessions.is_changing(&at("a")));
}

#[test]
fn the_archived_view_is_read_again_and_restores_from_it() {
    let mut fake = three();
    assert_eq!(fake.press(I::ShowArchived(true)), [R::ShowArchived(true)]);
    assert!(fake.state.sessions.archived && fake.state.sessions.rows.is_none());
    assert_eq!(fake.press(I::ShowArchived(true)), []);
    let mut fake = three();
    let asked = fake.press(I::Restore(at("a")));
    assert_eq!(change(&asked), ("a", &SessionChange::Restore));
}

#[test]
fn a_host_that_withholds_a_change_is_asked_nothing_and_named() {
    let mut fake = three();
    fake.state.serves = Serves::all_but(&[
        ConversationCapability::Rename,
        ConversationCapability::Delete,
    ]);
    assert_eq!(fake.press(I::StartRename(at("a"))), []);
    assert!(fake.state.renaming.is_none());
    let Some(PassingWord::Refused(problem)) = fake.state.take_notice() else {
        panic!("the refusal is said");
    };
    assert_eq!(
        problem.text(Locale::En),
        "Renaming a conversation is not available on this device."
    );
    assert_eq!(fake.press(I::AskDelete(at("a"))), []);
    assert_eq!(fake.state.deleting, None);
    assert_ne!(fake.press(I::Archive(at("a"))).len(), 0);
    fake.state.serves = Serves::all_but(&[
        ConversationCapability::Rename,
        ConversationCapability::Archive,
        ConversationCapability::Delete,
    ]);
    fake.press(I::OpenMenu(at("b")));
    assert_eq!(
        fake.state.menu, None,
        "a menu with nothing in it never opens"
    );
}

#[test]
fn more_is_asked_only_while_the_list_has_more() {
    let mut fake = three();
    assert_eq!(fake.press(I::MoreSessions), []);
    fake.state.sessions.more = true;
    assert_eq!(fake.press(I::MoreSessions), [R::MoreSessions]);
    fake.state.sessions.read_failed = Some(ConversationProblem::Unreachable);
    assert_eq!(fake.press(I::Refresh), [R::ReadSessions]);
    assert_eq!(fake.state.sessions.read_failed, None);
}
