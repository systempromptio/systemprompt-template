//! The answers a question dock puts together: the options picked, the text
//! typed, when the request is ready and what is sent for each question.

use systemprompt_harness_views::docks::question_draft::QuestionDraft;

use super::fixtures::{question, strings};

#[test]
fn typed_text_for_a_many_answer_question_counts_at_once_and_is_sent_after_the_picks() {
    let questions = vec![question("Where to?", &["Staging"], true)];
    let mut draft = QuestionDraft::new(&questions);
    let typed = strings(&["production"]);
    assert!(draft.has_answer(&typed));
    assert_eq!(
        draft.answers(&questions, &typed),
        vec![strings(&["production"])]
    );
    draft.toggle(0, 0);
    assert_eq!(
        draft.answers(&questions, &typed),
        vec![strings(&["Staging", "production"])]
    );
}

#[test]
fn typed_text_for_a_one_answer_question_takes_the_place_of_the_picked_option() {
    let questions = vec![question("Where to?", &["Staging"], false)];
    let mut draft = QuestionDraft::new(&questions);
    draft.toggle(0, 0);
    assert_eq!(
        draft.answers(&questions, &strings(&[""])),
        vec![strings(&["Staging"])]
    );
    assert_eq!(
        draft.answers(&questions, &strings(&["production"])),
        vec![strings(&["production"])]
    );
    assert!(draft.is_chosen(0, 0));
}

#[test]
fn a_blank_typed_answer_chooses_nothing() {
    let questions = vec![question("Where to?", &["Staging"], true)];
    let draft = QuestionDraft::new(&questions);
    let blank = strings(&["  \n"]);
    assert!(!draft.has_answer(&blank));
    assert_eq!(
        draft.answers(&questions, &blank),
        vec![Vec::<String>::new()]
    );
}

#[test]
fn a_request_with_no_answer_at_all_is_not_ready_to_send() {
    let questions = vec![
        question("Targets?", &["Staging"], true),
        question("Priority?", &["Now"], true),
    ];
    let mut draft = QuestionDraft::new(&questions);
    let untouched = strings(&["", ""]);
    assert!(!draft.has_answer(&untouched));
    assert!(!draft.has_answer(&[]));
    draft.toggle(1, 0);
    assert!(draft.has_answer(&untouched));
    draft.toggle(1, 0);
    assert!(!draft.has_answer(&untouched));
}

#[test]
fn a_request_is_sent_with_an_unanswered_question_left_as_an_empty_list() {
    let questions = vec![
        question("Targets?", &["Staging"], true),
        question("Priority?", &["Now"], true),
    ];
    let mut draft = QuestionDraft::new(&questions);
    draft.toggle(1, 0);
    let typed = strings(&["", ""]);
    assert!(draft.has_answer(&typed));
    assert_eq!(
        draft.answers(&questions, &typed),
        vec![Vec::new(), strings(&["Now"])]
    );
}

#[test]
fn the_answers_hold_one_list_per_question_in_order_with_picks_before_typed_text() {
    let questions = vec![
        question("Speed?", &["Fast", "Slow"], false),
        question("Tags?", &["One", "Two"], true),
        question("Notes?", &[], false),
        question("Confirm?", &["Yes"], false),
    ];
    let mut draft = QuestionDraft::new(&questions);
    draft.toggle(0, 0);
    draft.toggle(1, 1);
    let typed = strings(&["", " custom ", "free text", ""]);
    assert_eq!(
        draft.answers(&questions, &typed),
        vec![
            strings(&["Fast"]),
            strings(&["Two", "custom"]),
            strings(&["free text"]),
            Vec::new(),
        ]
    );
}

#[test]
fn a_question_without_options_is_answered_by_its_typed_text_alone() {
    let questions = vec![question("Notes?", &[], false)];
    let draft = QuestionDraft::new(&questions);
    assert!(!draft.has_answer(&strings(&[""])));
    let typed = strings(&["a pasted line"]);
    assert!(draft.has_answer(&typed));
    assert_eq!(
        draft.answers(&questions, &typed),
        vec![strings(&["a pasted line"])]
    );
}

#[test]
fn toggling_an_option_of_a_many_answer_question_adds_it_or_takes_it_away() {
    let questions = vec![question("Tags?", &["One", "Two"], true)];
    let mut draft = QuestionDraft::new(&questions);
    draft.toggle(0, 0);
    draft.toggle(0, 1);
    assert!(draft.is_chosen(0, 0));
    assert!(draft.is_chosen(0, 1));
    draft.toggle(0, 0);
    assert!(!draft.is_chosen(0, 0));
    assert!(draft.is_chosen(0, 1));
    assert_eq!(draft.answers(&questions, &[]), vec![strings(&["Two"])]);
}

#[test]
#[ignore = "parity ledger: answers are listed in option order with the typed text last, not in the order they were picked"]
fn the_answers_keep_the_order_they_were_picked_in() {
    let questions = vec![question("Tags?", &["One", "Two"], true)];
    let mut draft = QuestionDraft::new(&questions);
    draft.toggle(0, 1);
    draft.toggle(0, 0);
    assert_eq!(
        draft.answers(&questions, &[]),
        vec![strings(&["Two", "One"])]
    );
}

#[test]
#[ignore = "parity ledger: a typed answer is sent as typed, trimmed only, so escape sequences in pasted text are kept"]
fn escape_sequences_in_a_typed_answer_are_dropped() {
    let questions = vec![question("Where to?", &["Staging"], false)];
    let draft = QuestionDraft::new(&questions);
    let typed = strings(&["\u{1b}[31mblue\u{1b}[0m"]);
    assert_eq!(draft.answers(&questions, &typed), vec![strings(&["blue"])]);
}
