// DynWork's Settings as the product draws it: a row's words take the type
// roles (the name in the meta role, the value in the body role, the section's
// description in the meta role and the muted ink), the body is the regular
// weight, and a section that is chosen reaches rest within the soft fade's
// declared time, with or without reduced motion.

use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Runtime};
use systemprompt_ui_views::components::typography::TextRole;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::SettingsSection;

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{HZ, REGULAR, find, run, tokens};

const DYNWORK: Embedded = Embedded::Dynwork;

// The soft fade's declared time: DynWork's `base` duration, 180 ms.
const SOFT_SECONDS: f64 = 0.18;

fn opened(section: SettingsSection, dark: bool, reduced: bool) -> SettingsApp {
    let mut app = SettingsApp::new(DYNWORK, dark, SizeClass::Regular);
    app.section = Some(section);
    app.reduced = reduced;
    app
}

// Why: a fact row keys the row, not its two words; the name is its first
// styled text and the value its last.
fn part<S: 'static>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    let (fact, last) = match (key.strip_suffix("-name"), key.strip_suffix("-value")) {
        (Some(fact), _) => (fact, false),
        (_, Some(fact)) => (fact, true),
        _ => return find(rt, key),
    };
    let row = find(rt, fact);
    let mut words = rt
        .elements()
        .into_iter()
        .filter(|e| e.path != row.path && e.path.starts_with(&row.path) && e.text_style.is_some());
    let shown = if last {
        words.next_back()
    } else {
        words.next()
    };
    shown.unwrap_or_else(|| panic!("{fact} draws no {key}"))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_rows_words_take_the_meta_and_body_roles_in_both_schemes() {
    for dark in [false, true] {
        let rt = run(
            opened(SettingsSection::About, dark, false),
            view,
            REGULAR,
            dark,
        );
        let t = tokens(DYNWORK, dark);
        let meta = TextRole::Meta.style(t, SizeClass::Regular);
        let body = TextRole::Body.style(t, SizeClass::Regular);
        for (key, role, style) in [
            ("fact-version-name", TextRole::Meta, meta),
            ("settings-description", TextRole::Meta, meta),
            ("fact-version-value", TextRole::Body, body),
        ] {
            let shown = part(&rt, key)
                .text_style
                .unwrap_or_else(|| panic!("{key} has no text style"));
            assert!(close(shown.size, style.size), "{key}: {}", shown.size);
            assert!(close(shown.weight, style.weight), "{key}: {}", shown.weight);
            assert_eq!(part(&rt, key).text_color, Some(role.ink(t)), "{key}");
        }
        assert!(meta.size <= body.size, "the description outgrew the name");
    }
}

#[test]
fn the_body_is_the_regular_weight() {
    for dark in [false, true] {
        let rt = run(
            opened(SettingsSection::About, dark, false),
            view,
            REGULAR,
            dark,
        );
        let value = part(&rt, "fact-version-value")
            .text_style
            .expect("the value has a text style");
        assert!(close(value.weight, 400.0), "{}", value.weight);
    }
}

fn rest_after_choosing(reduced: bool) {
    let mut rt = run(
        opened(SettingsSection::About, false, reduced),
        view,
        REGULAR,
        false,
    );
    rt.update(|app, _| app.section = Some(SettingsSection::Permissions));
    rt.frame(0.0);
    let frames = (SOFT_SECONDS * HZ).ceil() as usize + 2;
    for _ in 0..frames {
        rt.frame(1.0 / HZ);
    }
    let section = find(&rt, "settings-section");
    assert!(
        close(section.opacity, 1.0),
        "reduced {reduced}: {}",
        section.opacity
    );
    assert!(
        close(section.scale, 1.0),
        "reduced {reduced}: {}",
        section.scale
    );
    let rest = section.rect;
    rt.frame(1.0 / HZ);
    assert_eq!(
        find(&rt, "settings-section").rect,
        rest,
        "reduced {reduced}"
    );
}

#[test]
fn a_chosen_section_is_at_rest_within_the_soft_fade() {
    rest_after_choosing(false);
}

#[test]
fn a_chosen_section_is_at_rest_under_reduced_motion() {
    rest_after_choosing(true);
}

#[test]
fn the_soft_fade_rides_the_themes_hover_spring() {
    let declared = serde_json::from_str::<serde_json::Value>(DYNWORK.declaration())
        .expect("the declaration parses");
    let soft = &declared["motion"]["transitions"]["soft"];
    assert_eq!(soft["duration"], "base");
    assert_eq!(soft["easing"], "ease-out");
    let base = declared["motion"]["durations"]["base"]
        .as_f64()
        .expect("base");
    assert!((base / 1000.0 - SOFT_SECONDS).abs() < 1e-9);
    for dark in [false, true] {
        let hover = tokens(DYNWORK, dark).motion.hover.duration;
        assert!(
            f64::from(hover) - SOFT_SECONDS < 1e-6,
            "dark {dark}: {hover}"
        );
    }
}
