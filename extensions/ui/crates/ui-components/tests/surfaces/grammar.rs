//! The kit's single components: the type scale, chips, the notice grammar,
//! the spinner, the focus ring, the brand mark and the one surface radius.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::chip::{Chip, ChipSize, ChipTone};
use systemprompt_ui_components::contrast::{self, ratio};
use systemprompt_ui_components::indicators::{Spinner, SpinnerSize};
use systemprompt_ui_components::notice::{
    CONNECTION_STRIP_KEY, Callout, CalloutTone, ConnectionStrip, InlineNotice,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::surface::{Notch, corners};
use systemprompt_ui_components::theme::rune::{Cx, El, Family, Key, col, row};
use systemprompt_ui_components::theme::{Embedded, INTERFACE_FAMILIES, Tokens, UiTheme};
use systemprompt_ui_components::typography::TextRole;
use systemprompt_ui_components::{focus, text_field};

use crate::{element, field, key, node, runtime, runtime_in, scheme_tokens};

fn every() -> Vec<(String, &'static Tokens)> {
    let mut all = Vec::new();
    for brand in [Embedded::Systemprompt, Embedded::Graphite] {
        for dark in [false, true] {
            all.push((
                format!("{brand:?} dark={dark}"),
                UiTheme::embedded(brand).tokens(dark),
            ));
        }
    }
    all
}

const CLASSES: [SizeClass; 3] = [SizeClass::Compact, SizeClass::Regular, SizeClass::Wide];

#[test]
fn the_type_scale_never_grows_down_the_roles_and_never_drops_under_the_floor() {
    let chain = [
        TextRole::Figure,
        TextRole::PageTitle,
        TextRole::SectionTitle,
        TextRole::ItemTitle,
        TextRole::Body,
        TextRole::Meta,
        TextRole::Caption,
    ];
    for (name, t) in every() {
        for class in CLASSES {
            let sizes: Vec<f32> = chain.iter().map(|r| r.style(t, class).size).collect();
            assert!(
                sizes.windows(2).all(|w| w[0] >= w[1]),
                "{name} {class:?}: {sizes:?}"
            );
            let floor = if class.is_compact() { 13.0 } else { 12.0 };
            for which in TextRole::ALL {
                let size = which.style(t, class).size;
                assert!(size >= floor, "{name} {class:?} {which:?}: {size}");
            }
        }
    }
}

#[test]
fn titles_are_semibold_in_the_display_family_and_body_is_not() {
    for (name, t) in every() {
        let body = TextRole::Body.style(t, SizeClass::Regular);
        for which in [
            TextRole::PageTitle,
            TextRole::SectionTitle,
            TextRole::ItemTitle,
            TextRole::Figure,
        ] {
            let s = which.style(t, SizeClass::Regular);
            assert_eq!(s.family, t.headings.title.family, "{name} {which:?}");
            assert_eq!(s.weight, t.headings.title.weight, "{name} {which:?}");
            assert!(s.weight > body.weight, "{name} {which:?}");
        }
        assert_eq!(
            body.family, t.headings.title.family,
            "{name}: one interface face"
        );
    }
}

// Decision 18: every interface role leads with the platform's face, mono is
// the system's monospaced slot, and only the wordmark is in the brand face.
#[test]
fn interface_text_is_the_platform_face_and_only_the_wordmark_the_brand() {
    let first = INTERFACE_FAMILIES[0];
    for (name, t) in every() {
        for which in TextRole::ALL {
            let family = which.style(t, SizeClass::Regular).family;
            let Family::Named(list) = family else {
                assert_eq!(which, TextRole::Mono, "{name} {which:?}: {family:?}");
                assert_eq!(family, Family::SystemMono, "{name}");
                continue;
            };
            let leads = list.trim_start_matches('"').starts_with(first);
            if which == TextRole::Wordmark {
                if name.starts_with("Systemprompt") {
                    assert!(list.starts_with("\"Open Sans\""), "{name}: wordmark {list}");
                }
            } else {
                assert!(leads, "{name} {which:?}: {list}");
            }
        }
    }
}

// The system face at the body step keeps a desktop row's text at 13 to 14
// points, and its line box fits the shortest desktop row (28 points).
#[test]
fn body_and_wordmark_fit_a_desktop_row() {
    for (name, t) in every() {
        for which in [TextRole::Body, TextRole::Wordmark] {
            let s = which.style(t, SizeClass::Regular);
            assert!(
                (13.0..=14.0).contains(&s.size),
                "{name} {which:?}: {}",
                s.size
            );
            assert!(s.line_height <= 28.0, "{name} {which:?}: {}", s.line_height);
        }
    }
}

#[test]
fn the_focus_ring_reaches_non_text_contrast_on_every_surface() {
    for (name, t) in every() {
        let ink = focus::color(t);
        for surface in focus::surfaces(t) {
            let r = ratio(ink, surface);
            assert!(r >= contrast::NON_TEXT, "{name}: {r}");
        }
        assert!(focus::width(t) > 0.0 && focus::offset(t) > 0.0, "{name}");
    }
}

// A field at rest wears the quiet field border, one hairline on all four
// sides; only focus draws the accent edge.
#[test]
fn a_resting_text_fields_edge_is_the_quiet_field_border() {
    for (name, t) in every() {
        assert_eq!(text_field::edge(t), t.kit.c.border_base, "{name}");
        assert_ne!(text_field::edge(t), text_field::indicator(t), "{name}");
        assert!(
            t.layout.edge <= t.layout.hairline,
            "{name}: the sides are no heavier than the bottom"
        );
    }
}

// NF-49: a focused field reads as a field on every ground it sits on: its
// focus indicator, the bottom edge, reaches 3:1 on each.
#[test]
fn a_focused_text_fields_indicator_reaches_non_text_contrast_on_every_ground() {
    for (name, t) in every() {
        let ink = text_field::indicator(t);
        let c = &t.kit.c;
        for ground in [c.page, c.bg_base, c.layer_01, text_field::fill(t)] {
            let r = ratio(ink, ground);
            assert!(r >= contrast::NON_TEXT, "{name}: {r}");
        }
    }
}

#[test]
fn every_surface_takes_one_small_radius_in_every_theme() {
    for (name, t) in every() {
        for notch in [Notch::Small, Notch::Medium, Notch::Large] {
            let radii = corners(t, notch);
            assert!(
                radii.iter().all(|r| r.total_cmp(&radii[0]).is_eq()),
                "{name} {notch:?}"
            );
            assert!(
                (radii[0] - t.layout.control_radius).abs() < f32::EPSILON,
                "{name} {notch:?}: {} is not the control radius",
                radii[0]
            );
        }
    }
}

fn chips(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    let mut line = row();
    for (i, tone) in ChipTone::ALL.into_iter().enumerate() {
        line = line.child(
            Chip::new(format!("chip-{i}"), "Not synced")
                .tone(tone)
                .build(t),
        );
    }
    col().child(line).child(
        Chip::new("filter", "Decisions")
            .size(ChipSize::Md)
            .tone(ChipTone::AccentSubtle)
            .count(4)
            .selected(true)
            .size_class(SizeClass::Compact)
            .on_press(|(): &mut ()| {})
            .build(t),
    )
}

#[test]
fn a_chip_keeps_its_label_off_the_border_and_a_pressable_one_meets_the_target() {
    let rt = runtime((), chips);
    let t = crate::tokens_static();
    for size in [ChipSize::Sm, ChipSize::Md] {
        assert!(size.inset(t) >= size.height(t) / 2.0);
    }
    for i in 0..ChipTone::ALL.len() {
        let chip = element(&rt, &format!("chip-{i}"));
        let tree = rt.accessibility_json();
        let n = node(&tree, &format!("chip-{i}"));
        assert_eq!(field(n, "name"), Some("Not synced"), "{n:#}");
        assert!(!chip.focusable);
    }
    let filter = element(&rt, "filter");
    assert!(filter.focusable);
    assert!(
        filter.rect[3] >= t.layout.min_hit_target,
        "{:?}",
        filter.rect
    );
    let tree = rt.accessibility_json();
    assert_eq!(field(node(&tree, "filter"), "name"), Some("Decisions, 4"));
}

#[test]
fn a_selected_chip_never_takes_the_accent_fill() {
    for (name, t) in every() {
        let accent = t.kit.c.bg_accent;
        let _ = name;
        assert_ne!(t.colors.accent_subtle, accent);
    }
}

fn notices(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    col()
        .child(
            ConnectionStrip::new("Offline")
                .saved("Saved 2 min ago")
                .action("Retry", |(): &mut ()| {})
                .build(t),
        )
        .child(InlineNotice::new("inline", "Models did not load.").build(t))
        .child(
            Callout::new(
                "callout",
                CalloutTone::Danger,
                "Rolled back",
                "The rule set was refused.",
            )
            .next_step("Fix the scope.")
            .build(t),
        )
}

#[test]
fn notices_speak_at_their_weight() {
    let rt = runtime((), notices);
    let tree = rt.accessibility_json();
    let strip = node(&tree, CONNECTION_STRIP_KEY);
    assert_eq!(
        field(strip, "name"),
        Some("Offline. Saved 2 min ago"),
        "{strip:#}"
    );
    let inline = node(&tree, "inline");
    assert_eq!(field(inline, "name"), Some("Models did not load."));
    let callout = node(&tree, "callout");
    assert_eq!(field(callout, "role"), Some("alert"), "{callout:#}");
    assert_eq!(field(callout, "name"), Some("Rolled back"));
}

fn spinners(reduced: &bool, cx: &mut Cx<bool>) -> El {
    let t = scheme_tokens(cx);
    let mut line = row();
    for (i, size) in [SpinnerSize::Small, SpinnerSize::Medium, SpinnerSize::Large]
        .into_iter()
        .enumerate()
    {
        line = line.child(
            Spinner::new()
                .label("Loading")
                .size(size)
                .reduced_motion(*reduced)
                .build(t)
                .key(format!("spinner-{i}")),
        );
    }
    line
}

#[test]
fn spinners_are_12_16_and_20_and_still_dots_under_reduced_motion() {
    let t = crate::tokens_static();
    let sides: Vec<f32> = [SpinnerSize::Small, SpinnerSize::Medium, SpinnerSize::Large]
        .iter()
        .map(|s| s.side(t))
        .collect();
    assert_eq!(sides, [12.0, 16.0, 20.0]);
    let moving = runtime(false, spinners);
    assert!(
        moving
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("arc"))
    );
    let still = runtime(true, spinners);
    assert!(
        still
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("dot-2"))
    );
    assert!(
        !still
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some("arc"))
    );
    for i in 0..3 {
        assert!(crate::busy(&still, &format!("spinner-{i}")));
    }
}

fn buttons(_: &(), cx: &mut Cx<()>) -> El {
    let t = scheme_tokens(cx);
    let pair = |key: &str, busy: bool, glyph: bool| {
        let mut p = ButtonProps::new(key.to_owned(), "Approve")
            .kind(ButtonKind::Primary)
            .busy(busy);
        if glyph {
            p = p.glyph(t.kit.glyph.check);
        }
        p.view(t, |(): &mut ()| {})
    };
    col()
        .child(
            row()
                .child(pair("idle", false, true))
                .child(pair("busy", true, true)),
        )
        .child(
            row()
                .child(pair("idle-plain", false, false))
                .child(pair("busy-plain", true, false)),
        )
}

#[test]
fn a_busy_button_keeps_its_width() {
    let mut rt = runtime((), buttons);
    crate::settle(&mut rt);
    for (idle, busy) in [("idle", "busy"), ("idle-plain", "busy-plain")] {
        let (a, b) = (element(&rt, idle).rect, element(&rt, busy).rect);
        assert!((a[2] - b[2]).abs() < 0.5, "{idle}: {a:?} against {b:?}");
    }
}

#[test]
fn keyboard_focus_shows_on_a_pressable_chip() {
    let mut rt = runtime_in(false, (), chips);
    key(&mut rt, Key::Tab);
    let filter = element(&rt, "filter");
    assert!(filter.focused && filter.focus_visible, "{filter:?}");
}
