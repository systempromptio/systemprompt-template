//! The reader's text preferences: a size step moves every role and keeps the
//! ramp's proportions, a chosen face leads the list with the theme's behind
//! it, and clearing the choice hands back the brand's exact tokens.

use std::sync::Mutex;

use systemprompt_ui_theme::rune::Family;
use systemprompt_ui_theme::{Embedded, TextPrefs, UiTheme, set_text, text};

// Why: the choice is process state; the tests that set it take turns.
static SWITCH: Mutex<()> = Mutex::new(());

fn theme() -> &'static UiTheme {
    UiTheme::embedded(Embedded::Systemprompt)
}

fn step(size_step: i8) -> TextPrefs {
    TextPrefs {
        size_step,
        ..TextPrefs::default()
    }
}

#[test]
fn a_size_step_moves_body_and_keeps_its_ratio_to_title() {
    let _turn = SWITCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    set_text(TextPrefs::default());
    let brand = theme().tokens(false);
    set_text(step(2));
    let larger = theme().tokens(false);
    set_text(TextPrefs::default());
    assert!(larger.kit.ty.body.size > brand.kit.ty.body.size);
    assert!(larger.kit.ty.ui.line_height > brand.kit.ty.ui.line_height);
    let before = brand.headings.title.size / brand.kit.ty.body.size;
    let after = larger.headings.title.size / larger.kit.ty.body.size;
    assert!((before - after).abs() < 1e-4, "{before} became {after}");
}

#[test]
fn clearing_the_choice_restores_the_brands_exact_tokens() {
    let _turn = SWITCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    set_text(TextPrefs::default());
    let brand = theme().tokens(true);
    set_text(TextPrefs {
        ui_family: Some("Iosevka Aile".to_owned()),
        code_family: Some("Iosevka".to_owned()),
        size_step: 1,
    });
    assert!(!std::ptr::eq(theme().tokens(true), brand));
    set_text(TextPrefs::default());
    assert!(std::ptr::eq(theme().tokens(true), brand));
}

#[test]
fn a_blank_family_and_a_step_out_of_range_fall_back() {
    let _turn = SWITCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    set_text(TextPrefs {
        ui_family: Some("   ".to_owned()),
        ..TextPrefs::default()
    });
    assert_eq!(text(), TextPrefs::default());
    set_text(step(9));
    assert_eq!(text().size_step, 3);
    set_text(step(-5));
    assert_eq!(text().size_step, -1);
    set_text(TextPrefs::default());
}

#[test]
fn a_chosen_face_leads_with_the_themes_behind_it() {
    let _turn = SWITCH
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    set_text(TextPrefs {
        ui_family: Some("Iosevka Aile".to_owned()),
        code_family: Some("Iosevka".to_owned()),
        size_step: 0,
    });
    let t = theme().tokens(false);
    set_text(TextPrefs::default());
    let (ui, _) = theme().families();
    match t.kit.ty.body.family {
        Family::Named(list) => {
            assert!(list.starts_with("\"Iosevka Aile\""), "{list}");
            assert!(list.ends_with(ui), "{list}");
        },
        other => panic!("body draws in {other:?}"),
    }
    match t.kit.ty.mono.family {
        Family::Named(list) => assert!(list.starts_with("\"Iosevka\""), "{list}"),
        other => panic!("code draws in {other:?}"),
    }
    assert_eq!(theme().tokens(false).kit.ty.mono.family, Family::SystemMono);
}
