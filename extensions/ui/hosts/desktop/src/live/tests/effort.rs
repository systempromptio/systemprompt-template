//! The effort chip joined to the send: a chosen level reaches the prompt, a
//! model with no levels hides the chip and sends none, and a switch to a
//! model without the chosen level drops it.

use std::path::PathBuf;

use systemprompt_engine::llm::EffortLevel;
use systemprompt_engine::run::{Delivery, ModelSpec};
use systemprompt_harness::client::screen::composer::Submission;
use systemprompt_ui_views::components::theme::rune::{Key, TextEdit};
use systemprompt_ui_views::composer::{ComposerIntent, ComposerState};
use systemprompt_ui_views::pickers::PickerIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::composer::prompt_input;
use super::super::{Effect, Event, LiveApp, intents};
use super::{session, signed_in};

fn model(id: &str, effort: &[&str]) -> ModelSpec {
    serde_json::from_value(serde_json::json!({
        "id": id, "name": id, "protocol": "messages", "effort": effort,
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn offering() -> LiveApp {
    let mut app = signed_in();
    app.on(Event::Models(vec![
        model("opus", &["low", "medium", "high"]),
        model("sonnet", &["low"]),
        model("plain", &[]),
    ]));
    app.model = Some("opus".to_owned());
    app.take_effects();
    app
}

fn chips(app: &LiveApp) -> ComposerState {
    let mut chips = app.composer.clone();
    app.effort_chip(&mut chips);
    chips
}

fn sent(app: &mut LiveApp) -> Option<EffortLevel> {
    app.composer.draft = TextEdit::new("Think hard");
    intents::composer(app, ComposerIntent::Send);
    let effects = app.take_effects();
    let outgoing = effects.iter().find_map(|e| match e {
        Effect::Start { outgoing, .. } | Effect::Send { outgoing, .. } => Some(outgoing),
        _ => None,
    });
    outgoing
        .unwrap_or_else(|| panic!("no send: {effects:?}"))
        .effort
        .clone()
}

fn choose(app: &mut LiveApp, level: &str) {
    intents::composer(app, ComposerIntent::PickEffort);
    intents::composer(app, ComposerIntent::Effort(RowRef(level.to_owned())));
}

#[test]
fn a_chosen_level_reaches_the_prompt() {
    let mut app = offering();
    intents::composer(&mut app, ComposerIntent::PickEffort);
    assert!(chips(&app).picking_effort, "a press opens the levels");
    intents::composer(&mut app, ComposerIntent::Effort(RowRef("high".to_owned())));
    let shown = chips(&app);
    assert!(!shown.picking_effort, "a choice closes the levels");
    assert_eq!(shown.effort, Some(EffortLevel::new("high")));
    let effort = sent(&mut app);
    assert_eq!(effort, Some(EffortLevel::new("high")));
    let submission = Submission {
        text: "Think hard".to_owned(),
        attachments: Vec::new(),
        delivery: Delivery::default(),
        form: None,
    };
    let input = prompt_input(
        session(1),
        PathBuf::from("/work/acme"),
        submission,
        (Some("opus".to_owned()), effort),
    );
    assert_eq!(input.effort, Some(EffortLevel::new("high")));
    assert_eq!(input.model.as_deref(), Some("opus"));
}

#[test]
fn the_default_level_sends_none() {
    let mut app = offering();
    choose(&mut app, "high");
    choose(&mut app, EffortLevel::DEFAULT);
    assert_eq!(chips(&app).effort, None);
    assert_eq!(sent(&mut app), None);
}

#[test]
fn a_model_with_no_levels_hides_the_chip_and_sends_none() {
    let mut app = offering();
    app.model = Some("plain".to_owned());
    let shown = chips(&app);
    assert!(shown.efforts.is_empty(), "no levels, no chip");
    intents::composer(&mut app, ComposerIntent::PickEffort);
    assert!(!chips(&app).picking_effort, "nothing to open");
    assert_eq!(sent(&mut app), None);
}

#[test]
fn switching_models_resets_an_unavailable_level() {
    let mut app = offering();
    choose(&mut app, "high");
    intents::picker(&mut app, PickerIntent::Choose(RowRef("sonnet".to_owned())));
    assert_eq!(chips(&app).effort, None, "sonnet offers no high");
    intents::picker(&mut app, PickerIntent::Choose(RowRef("opus".to_owned())));
    assert_eq!(chips(&app).effort, None, "the level is gone, not hidden");
    choose(&mut app, "low");
    intents::picker(&mut app, PickerIntent::Choose(RowRef("sonnet".to_owned())));
    assert_eq!(
        chips(&app).effort,
        Some(EffortLevel::new("low")),
        "a level both offer stays"
    );
    assert_eq!(sent(&mut app), Some(EffortLevel::new("low")));
}

#[test]
fn escape_closes_the_open_levels_and_passes_on_when_they_are_shut() {
    let mut app = offering();
    assert!(
        !app.escape_efforts(&Key::Escape),
        "nothing open, the key passes on"
    );
    intents::composer(&mut app, ComposerIntent::PickEffort);
    assert!(!app.escape_efforts(&Key::Enter), "only Escape closes them");
    assert!(chips(&app).picking_effort);
    assert!(app.escape_efforts(&Key::Escape));
    assert!(!chips(&app).picking_effort, "Escape closes the levels");
}
