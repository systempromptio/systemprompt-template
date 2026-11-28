//! The pickers' window-free state: which options a model or agent picker
//! offers for a query, and how the highlight follows opening, searching and
//! the arrow keys.

use systemprompt_engine::llm::Supports;
use systemprompt_engine::run::{ModelSpec, Protocol};
use systemprompt_harness_views::pickers::state::{
    Choice, Highlight, agent_choices, agent_label, model_choices,
};

fn model(id: &str, name: &str, context_window: u32) -> ModelSpec {
    ModelSpec {
        id: id.to_owned(),
        name: name.to_owned(),
        protocol: Protocol::Messages,
        context_window,
        max_output: 0,
        supports: Supports::default(),
    }
}

fn values(choices: &[Choice]) -> Vec<Option<&str>> {
    choices
        .iter()
        .map(|choice| choice.value.as_deref())
        .collect()
}

fn choices(count: usize, current: Option<usize>) -> Vec<Choice> {
    (0..count)
        .map(|index| Choice {
            value: Some(index.to_string()),
            title: index.to_string(),
            detail: None,
            badges: Vec::new(),
            current: current == Some(index),
        })
        .collect()
}

#[test]
fn the_model_picker_offers_the_default_then_each_model_in_list_order() {
    let models = [model("zeta", "Zeta", 200_000), model("alpha", "alpha", 0)];
    let offered = model_choices(&models, Some("alpha"), "");
    assert_eq!(values(&offered), [None, Some("zeta"), Some("alpha")]);
    assert!(!offered[0].current);
    assert!(offered[2].current);
    assert_eq!(offered[1].detail.as_deref(), Some("zeta"));
    assert_eq!(offered[2].detail, None);
    assert_eq!(offered[1].badges.len(), 2);
    assert_eq!(offered[2].badges.len(), 1);
}

#[test]
fn the_model_picker_searches_name_id_and_protocol() {
    let models = [
        model("claude-sonnet", "Sonnet", 0),
        model("gpt-x", "GPT", 0),
    ];
    let sonnet = model_choices(&models, None, "sonnet");
    assert_eq!(values(&sonnet), [None, Some("claude-sonnet")]);
    assert_eq!(
        values(&model_choices(&models, None, "gpt-x")),
        [Some("gpt-x")]
    );
    assert_eq!(model_choices(&models, None, "messages").len(), 2);
}

#[test]
fn a_picker_with_nothing_loaded_offers_nothing_and_fills_in_when_it_arrives() {
    assert!(model_choices(&[], None, "").is_empty());
    assert!(agent_choices(&[], None, "").is_empty());
    let arrived = model_choices(&[model("m", "M", 0)], None, "");
    assert_eq!(values(&arrived), [None, Some("m")]);
    assert!(arrived[0].current);
}

#[test]
fn the_agent_picker_offers_the_default_and_searches_descriptions() {
    let agents = [("build", Some("Writes code")), ("plan", None)];
    let offered = agent_choices(&agents, Some("plan"), "");
    assert_eq!(values(&offered), [None, Some("build"), Some("plan")]);
    assert!(offered[2].current);
    assert_eq!(
        values(&agent_choices(&agents, None, "code")),
        [Some("build")]
    );
    assert_eq!(agent_label(Some("plan")), "plan");
}

#[test]
fn opening_highlights_the_current_choice_or_else_the_first() {
    let mut highlight = Highlight::default();
    assert!(highlight.open(&choices(3, Some(2))));
    assert_eq!(highlight.active(), Some(2));
    assert!(!highlight.open(&choices(3, None)));
    assert!(highlight.close());
    assert!(highlight.open(&choices(3, None)));
    assert_eq!(highlight.active(), Some(0));
    assert!(highlight.close());
    assert!(!highlight.close());
    assert!(!highlight.is_open());
}

#[test]
fn a_search_highlights_its_first_row_and_clearing_it_returns_to_the_first_row() {
    let mut highlight = Highlight::default();
    highlight.open(&choices(4, None));
    highlight.step(4, 2);
    highlight.search("x".to_owned(), 3);
    assert_eq!(highlight.active(), Some(0));
    assert_eq!(highlight.query(), "x");
    highlight.step(3, 1);
    highlight.search(String::new(), 4);
    assert_eq!(highlight.active(), Some(0));
}

#[test]
#[ignore = "parity ledger: clearing a picker's search highlights the first row, not the current value"]
fn clearing_the_search_returns_to_the_current_value() {
    let mut highlight = Highlight::default();
    let offered = choices(4, Some(2));
    highlight.open(&offered);
    highlight.search("1".to_owned(), 1);
    highlight.search(String::new(), offered.len());
    assert_eq!(highlight.active(), Some(2));
}

#[test]
fn the_highlight_keeps_its_index_while_the_list_is_briefly_empty() {
    let mut highlight = Highlight::default();
    highlight.open(&choices(3, Some(1)));
    assert_eq!(highlight.chosen(Vec::new()), None);
    assert_eq!(highlight.active(), Some(1));
    let repopulated = highlight
        .chosen(choices(2, None))
        .map(|choice| choice.title);
    assert_eq!(repopulated.as_deref(), Some("1"));
}

#[test]
fn the_arrow_keys_move_the_highlight_and_enter_chooses_it() {
    let mut highlight = Highlight::default();
    highlight.open(&choices(3, None));
    highlight.step(3, -1);
    assert_eq!(highlight.active(), Some(2));
    highlight.step(3, 1);
    let chosen = highlight
        .chosen(choices(3, None))
        .map(|choice| choice.title);
    assert_eq!(chosen.as_deref(), Some("0"));
}

#[test]
fn a_search_that_matches_nothing_leaves_nothing_to_choose_and_still_closes() {
    let mut highlight = Highlight::default();
    highlight.open(&choices(3, None));
    highlight.search("zzz".to_owned(), 0);
    assert_eq!(highlight.active(), None);
    assert_eq!(highlight.chosen(Vec::new()), None);
    assert!(highlight.close());
}
