//! The kit fixes from the first styling review: the quiet destructive
//! button, the disabled label's floor, the field error line, the status
//! dot's off and connecting colours, the chosen chip, the selected row's
//! bounds, the select trigger beside a field and the dark selection tint.

use systemprompt_ui_components::button::{
    ButtonKind, ButtonProps, control_fill, danger_ink, disabled_ink,
};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::contrast::{self, ratio};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::{StatusDot, dot_ink};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::select::{SelectEvents, SelectProps};
use systemprompt_ui_components::text_field::{self, TextFieldProps};
use systemprompt_ui_components::theme::rune::{Color, Cx, El, ElementInfo, Runtime, TextEdit, col};
use systemprompt_ui_components::theme::rune_kit::root;
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use crate::{element, runtime_in, scheme_tokens};

fn tokens(dark: bool) -> &'static Tokens {
    UiTheme::embedded(Embedded::Systemprompt).tokens(dark)
}

fn texted<S: 'static>(rt: &Runtime<S>, words: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some(words))
        .unwrap_or_else(|| panic!("no text {words}"))
}

fn buttons(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(
            ButtonProps::new("out", "Sign out")
                .kind(ButtonKind::DangerQuiet)
                .view(t, |(): &mut ()| {}),
        )
        .child(
            ButtonProps::new("off", "Save")
                .disabled(true)
                .view(t, |(): &mut ()| {}),
        )
}

#[test]
fn a_quiet_destructive_button_is_bare_danger_ink_and_a_named_button() {
    for dark in [false, true] {
        let t = tokens(dark);
        let rt = runtime_in(dark, (), buttons);
        let out = element(&rt, "out");
        assert_eq!(out.role, "button");
        assert!(
            out.fill.a <= f32::EPSILON,
            "no fill at rest: {:?}",
            out.fill
        );
        assert_eq!(texted(&rt, "Sign out").text_color, Some(danger_ink(t)));
        assert!(ratio(danger_ink(t), t.kit.c.page) >= contrast::TEXT);
    }
}

#[test]
fn a_disabled_label_reaches_the_non_text_ratio_on_the_control_fill() {
    for dark in [false, true] {
        let t = tokens(dark);
        let ink = disabled_ink(t);
        let measured = ratio(ink, control_fill(t));
        assert!(measured >= contrast::NON_TEXT, "dark {dark}: {measured}");
        assert!(
            ratio(t.kit.c.text_base, control_fill(t)) > measured,
            "still reads as off"
        );
        let rt = runtime_in(dark, (), buttons);
        assert_eq!(texted(&rt, "Save").text_color, Some(ink));
    }
}

struct Form {
    email: TextEdit,
    model: Option<String>,
}

fn form(s: &Form, cx: &mut Cx<Form>) -> El {
    let t = scheme_tokens(cx);
    let mut layer = Vec::new();
    let options = ["Fast", "Thorough"].map(str::to_owned).to_vec();
    let select = SelectProps::new("model", "Model", options)
        .current(s.model.clone())
        .view(
            t,
            &mut layer,
            SelectEvents {
                open: Box::new(|_: &mut Form, _| {}),
                choose: Box::new(|s: &mut Form, v: &str| s.model = Some(v.to_owned())),
            },
        );
    let field = TextFieldProps::new("email", "Email")
        .error(Some("Enter an email address".to_owned()))
        .view(t, &s.email, |s: &mut Form| &mut s.email);
    root(col().child(field).child(select), layer)
}

fn new_form() -> Form {
    Form {
        email: TextEdit::default(),
        model: Some("Fast".to_owned()),
    }
}

#[test]
fn a_field_error_is_danger_ink_after_the_small_alert_glyph() {
    for dark in [false, true] {
        let t = tokens(dark);
        let rt = runtime_in(dark, new_form(), form);
        let words = element(&rt, "error");
        assert_eq!(words.text_color, Some(t.kit.c.danger.fg));
        let glyph = element(&rt, "error-glyph");
        assert!((glyph.rect[2] - t.icons.sm).abs() < 0.5, "{:?}", glyph.rect);
        assert!(glyph.rect[0] < words.rect[0], "the glyph leads the words");
        let tree = rt.accessibility_json();
        let group = crate::node(&tree, "email");
        assert_eq!(
            crate::field(group, "description"),
            Some("Enter an email address")
        );
    }
}

#[test]
fn a_select_trigger_stands_as_tall_as_a_field_with_the_same_edge() {
    for dark in [false, true] {
        let t = tokens(dark);
        let rt = runtime_in(dark, new_form(), form);
        let shell = element(&rt, "email-shell");
        let trigger = rt
            .elements()
            .into_iter()
            .find(|e| e.role == "combobox")
            .unwrap_or_else(|| panic!("no select trigger"));
        let (high, field) = (trigger.rect[3], shell.rect[3]);
        assert!((high - field).abs() < 0.5, "{high} against {field}");
        assert!((trigger.rect[3] - text_field::height(t)).abs() < 0.5);
        assert_eq!(trigger.fill, text_field::fill(t));
        assert_eq!(trigger.border_color, Some(text_field::edge(t)));
    }
}

fn dots(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(StatusDot::new("off", Tone::Neutral, "Turned off").build(t))
        .child(StatusDot::new("connecting", Tone::Info, "Connecting").build(t))
}

#[test]
fn an_off_dot_is_a_mid_grey_and_a_connecting_dot_reads_on_a_card() {
    for dark in [false, true] {
        let t = tokens(dark);
        let rt = runtime_in(dark, (), dots);
        let off = element(&rt, "off").fill;
        assert_eq!(off, t.colors.text_disabled);
        assert_ne!(off, t.kit.c.icon_muted, "not the muted ink");
        let card = t.kit.c.layer_01;
        assert!(
            ratio(off, card) < ratio(t.kit.c.text_base, card),
            "off sits under the base ink"
        );
        let connecting = element(&rt, "connecting").fill;
        assert_eq!(connecting, dot_ink(t, Tone::Info));
        assert!(ratio(connecting, card) >= contrast::TEXT, "dark {dark}");
    }
}

fn chips(chosen: &bool, cx: &mut Cx<bool>) -> El {
    let t = scheme_tokens(cx);
    col().child(
        Chip::new("all", "All")
            .selected(*chosen)
            .on_press(|_: &mut bool| {})
            .build(t),
    )
}

#[test]
fn a_chosen_chip_is_the_selection_tint_and_accent_ink_with_no_outline() {
    for dark in [false, true] {
        let t = tokens(dark);
        let rt = runtime_in(dark, true, chips);
        let pill = element(&rt, "pill");
        assert_eq!(pill.fill, t.colors.interaction_selected);
        assert_eq!(pill.border_color, None);
        assert_eq!(element(&rt, "label").text_color, Some(t.kit.c.text_accent));
        let rt = runtime_in(dark, false, chips);
        assert_eq!(element(&rt, "pill").fill, control_fill(t));
        assert_eq!(element(&rt, "label").text_color, Some(t.kit.c.text_base));
    }
}

fn rows(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .w_full()
        .child(
            ListRow::new("plain", "Plain")
                .on_press(|(): &mut ()| {})
                .build(t),
        )
        .child(
            ListRow::new("chosen", "Chosen")
                .selected(true)
                .on_press(|(): &mut ()| {})
                .build(t),
        )
}

#[test]
fn a_selected_row_tints_the_same_box_a_plain_row_hovers() {
    let rt = runtime_in(false, (), rows);
    let (plain, chosen) = (element(&rt, "plain").rect, element(&rt, "chosen").rect);
    assert!((plain[0] - chosen[0]).abs() < 0.5 && (plain[2] - chosen[2]).abs() < 0.5);
    assert_eq!(
        element(&rt, "chosen").fill,
        tokens(false).colors.interaction_selected
    );
}

// Why: a translucent tint as painted on the window, as the kit composes a
// layer for a secondary fill.
fn painted(t: &Tokens, tint: Color) -> Color {
    t.kit.c.page.mix(tint.alpha(1.0), tint.a)
}

fn chroma(c: Color) -> f32 {
    let [_, a, b, _] = c.to_oklab();
    a.hypot(b)
}

#[test]
fn the_dark_selection_is_an_accent_tint_apart_from_the_control_fill() {
    let t = tokens(true);
    let selected = painted(t, t.colors.interaction_selected);
    assert_ne!(selected, control_fill(t));
    assert!(
        chroma(selected) > chroma(control_fill(t)),
        "a tint, not a grey"
    );
    assert!(ratio(t.kit.c.text_base, selected) >= contrast::TEXT);
}
