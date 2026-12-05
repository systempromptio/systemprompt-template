//! The model picker beyond what `mod` covers: where it opens from, the
//! list it shows, the recent choices, the choice carried by the next send,
//! a choice the instance no longer offers, and the choice kept across a
//! relaunch through the saved prefs.

use systemprompt_device::view::AccountStatus;
use systemprompt_engine::run::EngineEvent;
use systemprompt_models::session::run::ModelSpec;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::ComposerIntent;
use systemprompt_ui_views::pickers::{PickerIntent, PickerKind, PickerList};
use systemprompt_ui_views::transcript::RowRef;

use super::super::intents::MODEL_CHIP;
use super::super::{Effect, Event, LiveApp, Prefs, Start, intents};
use super::{account, signed_in};

fn model(id: &str, name: &str) -> ModelSpec {
    serde_json::from_value(serde_json::json!({
        "id": id,
        "name": name,
        "protocol": "messages",
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

fn choose(app: &mut LiveApp, id: &str) {
    intents::picker(app, PickerIntent::Choose(RowRef(id.to_owned())));
}

#[test]
fn the_chip_and_the_open_intent_open_the_model_picker_and_only_it() {
    let mut app = signed_in();
    intents::composer(&mut app, ComposerIntent::PickModel);
    assert_eq!(app.picker.kind(), Some(PickerKind::Model));
    assert_eq!(app.picker.opener(), Some(MODEL_CHIP));
    let mut other = signed_in();
    intents::picker(&mut other, PickerIntent::Open(PickerKind::Agent));
    assert!(!other.picker.is_open());
    intents::picker(&mut other, PickerIntent::Open(PickerKind::Model));
    assert_eq!(other.picker.kind(), Some(PickerKind::Model));
}

#[test]
fn the_list_names_each_model_and_marks_the_current_and_recent() {
    let mut app = signed_in();
    app.on(Event::Models(vec![
        model("sonnet", "Claude Sonnet"),
        model("haiku", "haiku"),
    ]));
    choose(&mut app, "sonnet");
    let PickerList::Ready(items) = app.model_list() else {
        panic!("the list is ready once the models arrive");
    };
    let labels: Vec<&str> = items.iter().map(|i| i.label.as_str()).collect();
    assert_eq!(labels, ["Claude Sonnet", "haiku"]);
    assert_eq!(items[0].hint.as_deref(), Some("sonnet"));
    assert!(items[1].hint.is_none());
    assert!(items[0].current && !items[1].current);
    assert_eq!((items[0].recent, items[1].recent), (Some(0), None));
}

#[test]
fn the_recent_choices_keep_the_latest_first_once_each_and_at_most_five() {
    let mut app = signed_in();
    for id in ["a", "b", "c", "d", "e", "f", "c"] {
        choose(&mut app, id);
    }
    assert_eq!(app.recent_models, ["c", "f", "e", "d", "b"]);
    assert_eq!(app.model.as_deref(), Some("c"));
}

#[test]
fn the_chosen_model_goes_with_the_next_send() {
    let mut app = signed_in();
    choose(&mut app, "sonnet");
    app.composer.draft = TextEdit::new("Hello");
    intents::composer(&mut app, ComposerIntent::Send);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Start { outgoing, .. }] if outgoing.model.as_deref() == Some("sonnet")
    ));
}

#[test]
fn the_chip_shows_the_display_name_of_the_chosen_model() {
    let mut app = signed_in();
    assert!(app.model_name().is_none());
    choose(&mut app, "sonnet");
    assert_eq!(app.model_name(), Some("sonnet"));
    app.on(Event::Models(vec![model("sonnet", "Claude Sonnet")]));
    assert_eq!(app.model_name(), Some("Claude Sonnet"));
}

#[test]
fn a_choice_the_instance_no_longer_offers_is_dropped() {
    let mut app = signed_in();
    choose(&mut app, "retired");
    app.on(Event::Models(vec![model("sonnet", "Claude Sonnet")]));
    assert!(app.model.is_none());
    assert_eq!(app.recent_models, ["retired"]);
}

#[test]
fn a_saved_choice_outlives_the_empty_list_before_the_first_sync() {
    let mut app = signed_in();
    choose(&mut app, "sonnet");
    app.on(Event::Models(Vec::new()));
    assert_eq!(app.model.as_deref(), Some("sonnet"));
    app.on(Event::Models(vec![model("sonnet", "Claude Sonnet")]));
    assert_eq!(app.model.as_deref(), Some("sonnet"));
}

#[test]
fn retry_and_a_changed_catalogue_read_the_models_again() {
    let mut app = signed_in();
    intents::picker(&mut app, PickerIntent::Retry);
    assert!(matches!(&app.take_effects()[..], [Effect::LoadModels]));
    app.on(Event::Engine(vec![EngineEvent::ModelsChanged]));
    assert!(matches!(&app.take_effects()[..], [Effect::LoadModels]));
}

#[test]
fn the_choice_and_the_recent_list_survive_a_relaunch() {
    let mut app = signed_in();
    choose(&mut app, "haiku");
    choose(&mut app, "sonnet");
    let path =
        std::env::temp_dir().join(format!("harness-pickers-prefs-{}.json", std::process::id()));
    app.prefs().save(&path).unwrap_or_else(|e| panic!("{e}"));
    let prefs = Prefs::load(&path);
    std::fs::remove_file(&path).unwrap_or_else(|e| panic!("{e}"));
    let again = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project: Some("/work/acme".into()),
        prefs,
        default_instance: None,
        ..Start::default()
    });
    assert_eq!(again.model.as_deref(), Some("sonnet"));
    assert_eq!(again.recent_models, ["sonnet", "haiku"]);
}

#[test]
fn a_missing_prefs_file_opens_with_no_choice() {
    let path = std::env::temp_dir().join("harness-pickers-never-written.json");
    assert_eq!(Prefs::load(&path), Prefs::default());
}
