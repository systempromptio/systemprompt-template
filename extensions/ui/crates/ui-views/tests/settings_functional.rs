use systemprompt_ui_views::components::theme::rune::{Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::{
    SECTION_HEADING, SETTINGS_KEY, SettingsIntent, SettingsSection,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{BRAND, find, focused, has, press, read, run};

pub(crate) const WINDOW: (f32, f32) = (1000.0, 700.0);
pub(crate) const EDGE: f32 = 1.0;
const STOPS: usize = 80;

pub(crate) fn opened(section: SettingsSection) -> SettingsApp {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(section);
    app
}

pub(crate) fn open(section: SettingsSection) -> Runtime<SettingsApp> {
    run(opened(section), view, WINDOW, false)
}

pub(crate) fn tab_to<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    for _ in 0..STOPS {
        if focused(rt).as_deref() == Some(key) {
            return;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key), "Tab never reached {key}");
}

pub(crate) fn intents(rt: &mut Runtime<SettingsApp>) -> Vec<SettingsIntent> {
    read(rt, |app| app.intents.clone())
}

fn is_card(keys: &[String], key: &str) -> bool {
    key.starts_with("group-")
        && (key.ends_with("-card") || keys.iter().any(|k| *k == format!("{key}-rows")))
}

pub(crate) fn assert_fits<S: 'static>(rt: &Runtime<S>, window: (f32, f32)) {
    let all: Vec<_> = rt.elements().into_iter().filter(|e| !e.exiting).collect();
    let keys: Vec<String> = all.iter().filter_map(|e| e.key.clone()).collect();
    let cards: Vec<(String, [f32; 4])> = all
        .iter()
        .filter_map(|e| e.key.clone().map(|k| (k, e.rect)))
        .filter(|(k, _)| is_card(&keys, k))
        .collect();
    for e in all.iter().filter(|e| e.rect[2] > 0.0 && e.rect[3] > 0.0) {
        let right = e.rect[0] + e.rect[2];
        assert!(
            right <= window.0 + EDGE,
            "{:?} ends at {right}, past the window",
            e.key
        );
        for (card, r) in &cards {
            if e.key.as_deref() == Some(card.as_str()) {
                continue;
            }
            let inside = e.rect[0] >= r[0] - EDGE
                && e.rect[0] < r[0] + r[2]
                && e.rect[1] >= r[1] - EDGE
                && e.rect[1] + e.rect[3] <= r[1] + r[3] + EDGE;
            if inside {
                assert!(
                    right <= r[0] + r[2] + EDGE,
                    "{:?} ends at {right}, past its card {card} at {}",
                    e.key,
                    r[0] + r[2]
                );
            }
        }
    }
}

#[test]
fn every_page_has_the_settings_title_its_heading_and_the_main_region() {
    for section in SettingsSection::ALL {
        let rt = open(section);
        let root = find(&rt, SETTINGS_KEY);
        assert_eq!(root.role, "main", "{section:?}");
        assert!(root.label.is_some(), "{section:?}");
        let title = find(&rt, "settings-title");
        assert_eq!(title.role, "heading");
        assert_eq!(title.level, Some(1));
        let heading = find(&rt, SECTION_HEADING);
        assert_eq!(heading.role, "heading", "{section:?}");
        assert_eq!(heading.level, Some(2), "{section:?}");
        assert!(heading.label.is_some(), "{section:?}");
        assert_eq!(find(&rt, "settings-section").role, "tabpanel");
        assert_eq!(find(&rt, "settings-sections").role, "tablist");
        assert!(has(&rt, "settings-description"), "{section:?}");
    }
}

#[test]
fn no_page_is_wider_than_its_cards_or_a_1000_by_700_window() {
    for section in SettingsSection::ALL {
        for dark in [false, true] {
            let mut app = opened(section);
            app.dark = dark;
            let rt = run(app, view, WINDOW, dark);
            assert_fits(&rt, WINDOW);
        }
    }
}

#[test]
fn the_open_page_tab_reads_selected_and_no_other_does() {
    let rt = open(SettingsSection::Appearance);
    assert!(find(&rt, "section-appearance").item_selected);
    for other in ["section-account", "section-models", "section-about"] {
        assert!(!find(&rt, other).item_selected, "{other}");
    }
}

#[test]
fn the_default_model_row_reads_selected_and_the_other_does_not() {
    let rt = open(SettingsSection::Models);
    assert_eq!(find(&rt, "models").role, "radiogroup");
    assert!(find(&rt, "model-sonnet").item_selected);
    assert!(!find(&rt, "model-gpt").item_selected);
}

#[test]
fn tab_enters_the_pages_at_the_open_one_and_the_arrows_open_another() {
    let mut rt = open(SettingsSection::Account);
    tab_to(&mut rt, "section-account");
    for _ in 0..SettingsSection::ALL.len() {
        if focused(&rt).as_deref() == Some("section-about") {
            break;
        }
        press(&mut rt, Key::Down);
    }
    assert_eq!(focused(&rt).as_deref(), Some("section-about"));
    assert_eq!(
        intents(&mut rt).last(),
        Some(&SettingsIntent::OpenSection(SettingsSection::About))
    );
    assert_eq!(
        read(&mut rt, |app| app.section),
        Some(SettingsSection::About)
    );
}

#[test]
fn about_copy_diagnostics_is_reached_by_tab_and_pressed_with_space() {
    let mut rt = open(SettingsSection::About);
    tab_to(&mut rt, "copy-diagnostics");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(intents(&mut rt), [SettingsIntent::CopyDiagnostics]);
}

#[test]
fn account_switch_instance_is_reached_by_tab_and_pressed_with_space() {
    let mut rt = open(SettingsSection::Account);
    tab_to(&mut rt, "switch-instance");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(intents(&mut rt), [SettingsIntent::SwitchInstance]);
}

#[test]
fn permissions_add_rule_is_reached_by_tab_and_tries_the_draft_on_space() {
    let mut rt = open(SettingsSection::Permissions);
    assert!(!read(&mut rt, |app| app.draft.tried));
    tab_to(&mut rt, "rule-add");
    press(&mut rt, Key::Text(" ".into()));
    assert!(intents(&mut rt).contains(&SettingsIntent::AddRule));
    assert!(read(&mut rt, |app| app.draft.tried));
}

#[test]
fn models_the_other_model_is_reached_by_tab_and_chosen_with_space() {
    let mut rt = open(SettingsSection::Models);
    tab_to(&mut rt, "model-gpt");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(
        intents(&mut rt),
        [SettingsIntent::SetDefaultModel(RowRef("gpt".to_owned()))]
    );
}
