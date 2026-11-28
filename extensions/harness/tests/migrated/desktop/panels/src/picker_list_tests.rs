//! The shell's typeahead lists, the model and agent pickers: which rows a
//! query keeps, where the highlight starts and how it moves, and what Enter
//! takes.

use systemprompt_harness_views::pickers::state::{Choice, Highlight, agent_choices};

const AGENTS: [(&str, Option<&str>); 3] = [
    ("build", Some("Writes and edits code")),
    ("plan", Some("Reads only, proposes steps")),
    ("review", None),
];

fn titles(choices: &[Choice]) -> Vec<&str> {
    choices.iter().map(|choice| choice.title.as_str()).collect()
}

#[test]
fn a_query_keeps_only_rows_holding_every_word_in_any_case_across_fields() {
    let all = agent_choices(&AGENTS, None, "");
    assert_eq!(all.len(), 4);
    let kept = agent_choices(&AGENTS, None, "EDITS build");
    assert_eq!(titles(&kept), ["build"]);
    let by_description = agent_choices(&AGENTS, None, "proposes");
    assert_eq!(titles(&by_description), ["plan"]);
    assert!(agent_choices(&AGENTS, None, "build plan").is_empty());
}

#[test]
fn opening_highlights_the_current_row_and_a_second_open_changes_nothing() {
    let choices = agent_choices(&AGENTS, Some("plan"), "");
    let mut highlight = Highlight::default();
    assert!(!highlight.is_open());
    assert!(highlight.open(&choices));
    assert_eq!(highlight.active(), Some(2));
    assert_eq!(highlight.query(), "");
    highlight.step(choices.len(), 1);
    assert!(!highlight.open(&choices));
    assert_eq!(highlight.active(), Some(3));
}

#[test]
fn the_arrows_wrap_and_a_search_moves_the_highlight_to_its_first_row() {
    let choices = agent_choices(&AGENTS, None, "");
    let mut highlight = Highlight::default();
    highlight.open(&choices);
    assert_eq!(highlight.active(), Some(0));
    highlight.step(choices.len(), -1);
    assert_eq!(highlight.active(), Some(3));
    highlight.step(choices.len(), 1);
    assert_eq!(highlight.active(), Some(0));
    let narrowed = agent_choices(&AGENTS, None, "re");
    highlight.step(choices.len(), 2);
    highlight.search("re".to_owned(), narrowed.len());
    assert_eq!(highlight.query(), "re");
    assert_eq!(highlight.active(), Some(0));
    highlight.search("zzz".to_owned(), 0);
    assert_eq!(highlight.active(), None);
}

#[test]
fn enter_takes_the_highlighted_row_and_nothing_from_an_empty_list() {
    let choices = agent_choices(&AGENTS, None, "");
    let mut highlight = Highlight::default();
    highlight.open(&choices);
    highlight.step(choices.len(), 1);
    let chosen = highlight.chosen(choices).map(|choice| choice.value);
    assert_eq!(chosen, Some(Some("build".to_owned())));
    highlight.search("zzz".to_owned(), 0);
    assert_eq!(highlight.chosen(Vec::new()), None);
}

#[test]
fn closing_reports_whether_the_list_was_open_and_reopening_starts_fresh() {
    let choices = agent_choices(&AGENTS, Some("review"), "");
    let mut highlight = Highlight::default();
    assert!(!highlight.close());
    highlight.open(&choices);
    highlight.search("bu".to_owned(), 1);
    assert!(highlight.close());
    assert!(!highlight.is_open());
    highlight.open(&choices);
    assert_eq!(highlight.query(), "");
    assert_eq!(highlight.active(), Some(3));
}
