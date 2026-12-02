//! The native bar's density, radius and focus rules (05-native-feel.md
//! NF-28, NF-29, NF-32), read from the `scheme_tokens` in every brand and
//! scheme and from the element list: one control radius on every control, no
//! outline on a secondary button or a chip, desktop rows and controls 28 to 32
//! points with the 44 point touch minimum on Compact only, and a focus ring
//! only after keyboard input.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::code::CodeBlock;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{Cx, El, Key, TextEdit, col, row};
use systemprompt_ui_components::theme::rune_kit::{ButtonMetrics, ControlSize, glyphs};
use systemprompt_ui_components::theme::{Embedded, Tokens, UiTheme};

use crate::{click, element, key, runtime, scheme_tokens, settle, tokens_static};

const DESKTOP: std::ops::RangeInclusive<f32> = 28.0..=32.0;
const TOUCH: f32 = 44.0;
const BODY_MAX: f32 = 14.0;

fn every() -> Vec<(String, &'static Tokens)> {
    let mut all = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            all.push((
                format!("{} dark={dark}", brand.id()),
                UiTheme::embedded(brand).tokens(dark),
            ));
        }
    }
    all
}

struct Draft {
    search: TextEdit,
}

fn controls(state: &Draft, cx: &mut Cx<Draft>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(
            row()
                .child(
                    ButtonProps::new("primary", "Send")
                        .kind(ButtonKind::Primary)
                        .view(t, |_: &mut Draft| {}),
                )
                .child(
                    ButtonProps::new("secondary", "Retry")
                        .size(ButtonSize::Medium)
                        .view(t, |_: &mut Draft| {}),
                )
                .child(Chip::new("status", "Not synced").build(t))
                .child(
                    Chip::new("filter", "Decisions")
                        .on_press(|_: &mut Draft| {})
                        .build(t),
                ),
        )
        .child(ListRow::new("session", "A session").build(t))
        .child(
            TextFieldProps::new("search", "Search")
                .placeholder("Search sessions")
                .leading_icon(&glyphs::SEARCH)
                .view(t, &state.search, |s: &mut Draft| &mut s.search),
        )
}

fn draft() -> Draft {
    Draft {
        search: TextEdit::default(),
    }
}

#[test]
fn every_control_metric_draws_the_one_control_radius() {
    for (scheme, t) in every() {
        let r = t.layout.control_radius;
        assert!((r - 4.0).abs() < f32::EPSILON, "{scheme}: {r}");
        assert!(
            (t.kit.radius.sm - r).abs() < f32::EPSILON,
            "{scheme}: kit sm"
        );
        let m = &t.kit.metrics;
        let button = m.button.expect("button metrics");
        let icon = m.icon_button.expect("icon button metrics");
        for size in [ControlSize::Small, ControlSize::Regular, ControlSize::Large] {
            let b = button.get(size).radius;
            assert!((b - r).abs() < f32::EPSILON, "{scheme}: button {size:?}");
            assert!(
                (icon.get(size).radius - r).abs() < f32::EPSILON,
                "{scheme}: icon {size:?}"
            );
        }
        let field = m.field.expect("field metrics");
        assert!((field.radius - r).abs() < f32::EPSILON, "{scheme}: field");
        let popup = m.popup_row.expect("popup row metrics");
        assert!(
            (popup.radius - r).abs() < f32::EPSILON,
            "{scheme}: popup row"
        );
        assert!(
            t.shapes
                .control
                .iter()
                .all(|c| (c - r).abs() < f32::EPSILON),
            "{scheme}: control shape {:?}",
            t.shapes.control
        );
    }
}

#[test]
fn desktop_rows_bars_and_controls_are_a_tools_height() {
    for (scheme, t) in every() {
        for class in [SizeClass::Regular, SizeClass::Wide] {
            let rows = class.rows(t);
            for (what, h) in [
                ("bar", rows.bar),
                ("row", rows.row),
                ("control", rows.control),
                ("hit", rows.hit),
            ] {
                assert!(DESKTOP.contains(&h), "{scheme} {class:?} {what}: {h}");
            }
        }
        let button = t
            .kit
            .metrics
            .button
            .unwrap_or_else(|| ButtonMetrics::kit(&t.kit));
        for size in [ControlSize::Small, ControlSize::Regular, ControlSize::Large] {
            let h = button.get(size).height;
            assert!(h <= *DESKTOP.end(), "{scheme}: button {size:?} {h}");
        }
        let field = t.kit.metrics.field.expect("field metrics");
        assert!(
            DESKTOP.contains(&field.height),
            "{scheme}: field {}",
            field.height
        );
    }
}

#[test]
fn the_touch_minimum_applies_on_compact_only() {
    for (scheme, t) in every() {
        let rows = SizeClass::Compact.rows(t);
        for (what, h) in [
            ("bar", rows.bar),
            ("row", rows.row),
            ("control", rows.control),
            ("hit", rows.hit),
        ] {
            assert!(h >= TOUCH, "{scheme} compact {what}: {h}");
        }
        assert!(SizeClass::Regular.hit_target(t) < TOUCH, "{scheme}");
    }
}

#[test]
fn body_and_reading_copy_are_13_to_14_points_on_a_desktop() {
    for (scheme, t) in every() {
        assert!(
            t.kit.ty.ui.size <= BODY_MAX,
            "{scheme}: ui {}",
            t.kit.ty.ui.size
        );
        assert!(
            t.headings.prose.size <= BODY_MAX,
            "{scheme}: prose {}",
            t.headings.prose.size
        );
    }
}

#[test]
fn controls_draw_the_control_radius_and_no_outline_but_the_primary() {
    let rt = runtime(draft(), controls);
    let t = UiTheme::embedded(Embedded::Systemprompt).tokens(false);
    let r = t.layout.control_radius;
    for k in ["primary", "secondary", "session"] {
        let e = element(&rt, k);
        assert!((e.radius - r).abs() < 0.5, "{k}: radius {}", e.radius);
    }
    let pills: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.key.as_deref() == Some("pill"))
        .collect();
    assert_eq!(pills.len(), 2, "a status chip and a filter chip");
    let (status, filter) = (&pills[0], &pills[1]);
    assert!(
        status.radius > r,
        "a status mark stays a pill: {}",
        status.radius
    );
    assert!(
        (filter.radius - r).abs() < 0.5,
        "a pressable chip: {}",
        filter.radius
    );
    for e in [status, filter] {
        assert!(e.border_color.is_none(), "a chip draws an outline: {e:?}");
    }
    for k in ["primary", "secondary", "session"] {
        let e = element(&rt, k);
        assert!(e.border_color.is_none(), "{k} draws an outline: {e:?}");
    }
    for k in ["secondary", "session"] {
        let h = element(&rt, k).rect[3];
        assert!(DESKTOP.contains(&h), "{k}: height {h}");
    }
    assert!(element(&rt, "search-input").rect[3] <= *DESKTOP.end() + 0.5);
}

#[test]
fn no_ring_at_rest_or_after_a_click_and_one_after_tab() {
    let mut rt = runtime(draft(), controls);
    assert!(
        rt.elements().iter().all(|e| !e.focus_visible),
        "a ring shows at start"
    );
    click(&mut rt, "secondary");
    assert!(
        rt.elements().iter().all(|e| !e.focus_visible),
        "a click draws a ring"
    );
    key(&mut rt, Key::Tab);
    assert!(
        rt.elements().iter().any(|e| e.focused && e.focus_visible),
        "Tab shows the ring"
    );
}

fn code_compact(_: &(), cx: &mut Cx<()>) -> El {
    CodeBlock::new("code", "{}")
        .size_class(SizeClass::Compact)
        .view(scheme_tokens(cx), |(): &mut ()| {})
}

fn code_regular(_: &(), cx: &mut Cx<()>) -> El {
    CodeBlock::new("code", "{}").view(scheme_tokens(cx), |(): &mut ()| {})
}

#[test]
fn the_code_copy_button_is_the_touch_target_on_compact_only() {
    let hit = SizeClass::Compact.hit_target(tokens_static());
    let mut rt = runtime((), code_compact);
    settle(&mut rt);
    let r = element(&rt, "code-copy").rect;
    assert!(
        r[2] >= hit - 0.5 && r[3] >= hit - 0.5,
        "compact copy: {r:?}"
    );
    let mut rt = runtime((), code_regular);
    settle(&mut rt);
    let h = element(&rt, "code-copy").rect[3];
    assert!(h < TOUCH, "regular copy: {h}");
}
