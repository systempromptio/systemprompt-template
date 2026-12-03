//! Controls on the window's material: a secondary button and an unchosen
//! filter chip take the opaque control fill on and off the glass, so their
//! contrast never depends on the wallpaper; a quiet chip (a tab on the header)
//! has no fill and no edge until it is chosen, then the shared selection tint.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, control_fill, secondary_fill};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::environment::{self, Environment};
use systemprompt_ui_components::theme::rune::{Cx, El, col};
use systemprompt_ui_components::theme::{Embedded, UiTheme};

use crate::{element, runtime, scheme_tokens, settle, tokens_static};

fn on_glass() {
    environment::set(Environment::from_system(true, true, false, false, false));
}

fn off_glass() {
    environment::set(Environment::default());
}

fn quiet(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(
        Chip::new("tab", "Brain")
            .quiet(true)
            .on_press(|(): &mut ()| {})
            .build(t),
    )
}

fn chosen(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(
        Chip::new("tab", "Drive")
            .quiet(true)
            .selected(true)
            .on_press(|(): &mut ()| {})
            .build(t),
    )
}

fn filter(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(
        Chip::new("filter", "candidate")
            .on_press(|(): &mut ()| {})
            .build(t),
    )
}

fn secondary(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col().child(
        ButtonProps::new("open", "Choose folder")
            .kind(ButtonKind::Secondary)
            .view(t, |(): &mut ()| {}),
    )
}

#[test]
fn the_control_fill_is_opaque_on_and_off_the_glass() {
    for brand in Embedded::ALL {
        for dark in [false, true] {
            let t = UiTheme::embedded(brand).tokens(dark);
            on_glass();
            let glass = control_fill(t);
            off_glass();
            assert!(
                (glass.a - 1.0).abs() <= f32::EPSILON,
                "{} dark={dark}: {glass:?}",
                brand.id()
            );
            assert_eq!(glass, secondary_fill(t));
        }
    }
}

#[test]
fn a_quiet_chip_is_a_ghost_until_chosen() {
    let t = tokens_static();
    on_glass();
    let mut rt = runtime((), quiet);
    settle(&mut rt);
    let pill = element(&rt, "pill");
    assert!(
        pill.fill.a <= f32::EPSILON,
        "an unchosen tab fills: {pill:?}"
    );
    assert!(pill.border_color.is_none(), "an unchosen tab has an edge");
    let label = element(&rt, "label");
    assert_eq!(label.text_color, Some(t.kit.c.text_muted));
    let mut rt = runtime((), chosen);
    settle(&mut rt);
    let pill = element(&rt, "pill");
    assert_eq!(pill.fill, t.colors.interaction_selected);
    assert!(pill.border_color.is_none(), "a chosen tab has an edge");
    off_glass();
}

#[test]
fn filters_and_secondary_buttons_are_opaque_on_the_glass() {
    on_glass();
    let mut rt = runtime((), filter);
    settle(&mut rt);
    let pill = element(&rt, "pill");
    assert!(
        (pill.fill.a - 1.0).abs() <= f32::EPSILON,
        "the filter chip is see-through: {pill:?}"
    );
    let mut rt = runtime((), secondary);
    settle(&mut rt);
    let open = element(&rt, "open");
    assert!(
        (open.fill.a - 1.0).abs() <= f32::EPSILON,
        "the button is see-through: {open:?}"
    );
    assert!(open.border_color.is_none());
    off_glass();
}
