// The settings frame on the page scaffold: the open page's column keeps the
// form measure and sits at the leading edge after the nav column, the rule
// editor's Add is an intrinsic-width button on the trailing edge, a rule
// writes its pattern apart and is removed by a labelled button, About's
// copy is a labelled button inside the card under its facts, a fact's value
// sits beside its name, and a choice with no lines is one compact row.

use systemprompt_ui_views::components::page::FORM_MEASURE;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::SettingsSection;

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{BRAND, REGULAR, find, has, run};

const EDGE: f32 = 1.0;

fn opened(section: SettingsSection) -> SettingsApp {
    let mut app = SettingsApp::new(BRAND, false, SizeClass::Regular);
    app.section = Some(section);
    app
}

#[test]
fn the_page_column_keeps_the_form_measure_at_the_leading_edge() {
    let rt = run(opened(SettingsSection::About), view, REGULAR, false);
    let panel = find(&rt, "settings-section").rect;
    let column = find(&rt, "settings-column").rect;
    assert!(column[2] <= FORM_MEASURE + EDGE, "{column:?}");
    assert!((column[0] - panel[0]).abs() <= EDGE, "{column:?} {panel:?}");
}

#[test]
fn add_rule_is_an_intrinsic_button_on_the_trailing_edge() {
    let rt = run(opened(SettingsSection::Permissions), view, REGULAR, false);
    let form = find(&rt, "rule-editor").rect;
    let add = find(&rt, "rule-add").rect;
    assert!(add[2] < form[2] / 2.0, "{add:?} {form:?}");
    assert!(
        ((add[0] + add[2]) - (form[0] + form[2])).abs() <= EDGE,
        "{add:?} {form:?}"
    );
}

#[test]
fn a_rule_shows_its_pattern_apart_and_a_labelled_remove() {
    let rt = run(opened(SettingsSection::Permissions), view, REGULAR, false);
    assert!(has(&rt, "rule-r1-pattern"));
    let remove = find(&rt, "rule-r1-remove");
    assert_eq!(remove.label.as_deref(), Some("Remove rule"));
}

#[test]
fn about_copies_its_facts_with_a_labelled_button_inside_the_card() {
    let rt = run(opened(SettingsSection::About), view, REGULAR, false);
    let copy = find(&rt, "copy-diagnostics");
    assert_eq!(copy.label.as_deref(), Some("Copy diagnostics"));
    let card = find(&rt, "group-about").rect;
    let fact = find(&rt, "fact-version").rect;
    assert!(
        copy.rect[1] + copy.rect[3] <= card[1] + card[3] + EDGE,
        "{:?} {card:?}",
        copy.rect
    );
    assert!(
        (copy.rect[0] - fact[0]).abs() <= EDGE,
        "{:?} {fact:?}",
        copy.rect
    );
}

#[test]
fn the_colour_scheme_is_one_compact_row_of_choices() {
    let rt = run(opened(SettingsSection::Appearance), view, REGULAR, false);
    let first = find(&rt, "scheme-0").rect;
    let last = find(&rt, "scheme-2").rect;
    assert!((first[1] - last[1]).abs() <= EDGE, "{first:?} {last:?}");
    assert!(last[0] > first[0] + first[2], "{first:?} {last:?}");
}
