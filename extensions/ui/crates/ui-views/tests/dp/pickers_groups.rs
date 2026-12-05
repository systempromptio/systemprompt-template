// The model modal's list as NF-45 asks: groups by provider with Recent
// first and "Other" last, 40 pt rows with quiet tags from real fields, the
// keyboard's fill and the chosen check on different rows, the detail as a
// card beside the dialog (or none), and a quiet close button.

use systemprompt_models::session::run::ModelProvider;
use systemprompt_ui_views::components::theme::rune::Runtime;
use systemprompt_ui_views::pickers::{PickerKind, PickerList, Ranked, model_items, ranked};

use crate::dp::{
    BRAND, DESKTOP, DpHost, MODEL_CHIP, REGULAR, WIDE, find, has, models, run_at, settle,
};

fn opened(mut host: DpHost) -> DpHost {
    host.list = ready();
    host.picker.open(PickerKind::Model, MODEL_CHIP);
    host
}

fn ready() -> PickerList {
    PickerList::Ready(model_items(
        &models(),
        Some("claude-sonnet"),
        &["claude-opus".to_owned()],
    ))
}

fn tags_of(rt: &Runtime<DpHost>, id: &str) -> Vec<String> {
    let row = format!("picker-option-{id}");
    rt.elements()
        .into_iter()
        .filter(|e| {
            e.key.as_deref().is_some_and(|k| k.starts_with("tag-")) && e.path.contains(&row)
        })
        .filter_map(|e| e.text)
        .collect()
}

// The current model carries a check, and each model's quiet tags come from
// its own data: reasoning and vision from what it supports, "Free" only at
// a published price of nothing.
#[test]
fn the_current_model_is_checked_and_tagged_from_its_fields() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP)), DESKTOP);
    settle(&mut rt);
    let check = find(&rt, "current");
    assert!(
        check.path.contains("picker-option-claude-sonnet"),
        "{}",
        check.path
    );
    assert_eq!(tags_of(&rt, "claude-sonnet"), ["Reasoning", "Vision"]);
    assert_eq!(tags_of(&rt, "local-qwen"), ["Free"]);
    assert!(tags_of(&rt, "claude-opus").is_empty(), "no field, no tag");
}

// Rows are 40 pt in the modal at Regular and Wide.
#[test]
fn model_rows_are_forty_points_in_the_modal() {
    for size in [REGULAR, WIDE] {
        let mut rt = run_at(opened(DpHost::new(BRAND, false, size)), size);
        settle(&mut rt);
        let row = find(&rt, "picker-option-claude-opus").rect[3];
        assert!(row >= 39.5, "{size:?}: {row}");
    }
}

// With the query empty: Recent first, then each provider in catalogue
// order under its display name, a model with no provider last in "Other".
#[test]
fn models_group_by_provider_with_recent_first_and_other_last() {
    let PickerList::Ready(items) = ready() else {
        unreachable!()
    };
    let lines = ranked(&items, "");
    let shape: Vec<String> = lines
        .iter()
        .map(|l| match l {
            Ranked::Header(g) => format!("# {g}"),
            Ranked::Row { item, .. } => items[*item].id.to_string(),
        })
        .collect();
    assert_eq!(
        shape,
        [
            "# Recent",
            "claude-opus",
            "# Anthropic",
            "claude-sonnet",
            "claude-haiku",
            "# OpenAI",
            "gpt-mini",
            "# Other",
            "local-qwen",
        ]
    );
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP)), DESKTOP);
    settle(&mut rt);
    for group in ["Recent", "Anthropic", "OpenAI", "Other"] {
        assert!(
            has(&rt, &format!("picker-group-{group}")),
            "{group} heading"
        );
    }
    assert!(!has(&rt, "picker-group-Messages API"), "not by protocol");
}

#[test]
fn an_unknown_provider_takes_its_name_or_its_id_title_cased() {
    let mut specs = models();
    specs[0].provider = Some(ModelProvider {
        id: "mistral-ai".into(),
        name: None,
    });
    specs[1].provider = Some(ModelProvider {
        id: "acme".into(),
        name: Some("Acme Cloud".to_owned()),
    });
    let items = model_items(&specs, None, &[]);
    assert_eq!(items[0].group, "Mistral Ai");
    assert_eq!(items[1].group, "Acme Cloud");
    assert_eq!(items[4].group, "Other");
}

// The keyboard's active row is the fill, the chosen model the check, and
// at rest they are two different rows.
#[test]
fn the_highlight_and_the_check_are_different_rows() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP)), DESKTOP);
    settle(&mut rt);
    let active = find(&rt, "picker-option-claude-opus");
    let chosen = find(&rt, "picker-option-claude-sonnet");
    assert_ne!(active.fill, chosen.fill, "the active row alone is filled");
    assert!(
        find(&rt, "current")
            .path
            .contains("picker-option-claude-sonnet")
    );
    assert!(!rt.elements().iter().any(|e| {
        e.key.as_deref() == Some("current") && e.path.contains("picker-option-claude-opus")
    }));
}

// The detail is a card on the overlay layer beside the active row, and it
// is left out where the window has no room beside the dialog.
#[test]
fn the_detail_card_sits_beside_the_row_or_not_at_all() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, WIDE)), WIDE);
    settle(&mut rt);
    let panel = find(&rt, "picker-panel").rect;
    let card = find(&rt, "picker-detail").rect;
    assert!(
        card[0] >= panel[0] + panel[2],
        "beside the dialog: {card:?}"
    );
    assert!(!find(&rt, "picker-detail").path.contains("picker-panel"));
    let narrow = (820.0, 600.0);
    let mut rt = run_at(opened(DpHost::new(BRAND, false, narrow)), narrow);
    settle(&mut rt);
    assert!(!has(&rt, "picker-detail"), "no room, no card");
}

// The close control is quiet: no fill at rest.
#[test]
fn the_close_button_has_no_fill_at_rest() {
    let mut rt = run_at(opened(DpHost::new(BRAND, false, DESKTOP)), DESKTOP);
    settle(&mut rt);
    assert!(find(&rt, "picker-close").fill.a < 0.01);
}
