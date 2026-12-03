//! One radio option: the round control and its words.

use systemprompt_ui_theme::Tokens;
use systemprompt_ui_theme::rune::{Color, El, TextStyle, col, el, row, text};
use systemprompt_ui_theme::rune_kit::State;

use crate::size_class::SizeClass;
use crate::typography::TextRole;

// Why: the dot's share of the control's side, the proportion a native
// radio's dot keeps at every size.
const DOT: f32 = 0.375;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Look {
    pub(super) checked: bool,
    pub(super) disabled: bool,
    pub(super) invalid: bool,
    pub(super) shown: State,
}

// Why: the control's fill and edge for each rung of the state ladder:
// rest on the control ground with the control edge, hover a visible step of
// both, checked the accent fill, invalid the danger edge, disabled the
// dedicated disabled roles.
fn paint(t: &Tokens, look: Look) -> (Color, Color) {
    let c = &t.kit.c;
    let ground = c.surface_base;
    match look {
        Look { disabled: true, .. } => (c.surface_disabled, c.border_disabled),
        Look {
            checked: true,
            shown,
            ..
        } => {
            let fill = match shown {
                State::Hover => t.kit.on(c.contrast_hover, c.bg_accent),
                State::Pressed => t.kit.on(c.contrast_pressed, c.bg_accent),
                _ => c.bg_accent,
            };
            (fill, fill)
        },
        Look { invalid: true, .. } => (ground, c.danger.fg),
        Look {
            shown: State::Hover,
            ..
        } => (t.kit.on(c.hover, ground), c.border_strong),
        Look {
            shown: State::Pressed,
            ..
        } => (t.kit.on(c.pressed, ground), c.border_strong),
        _ => (ground, c.std_border),
    }
}

fn control(t: &Tokens, look: Look) -> El {
    let c = &t.kit.c;
    let side = t.icons.sm;
    let (fill, edge) = paint(t, look);
    let mut circle = el()
        .key("control")
        .size(side, side)
        .center()
        .radius(t.layout.radius_full)
        .fill(fill)
        .border(t.layout.edge, edge)
        .token_motion(t.kit.motion.control);
    if look.shown == State::Rest && !look.disabled {
        let hover = if look.checked {
            t.kit.on(c.contrast_hover, c.bg_accent)
        } else {
            t.kit.on(c.hover, c.surface_base)
        };
        let rim = if look.checked { hover } else { c.border_strong };
        circle = circle.hover_fill(hover).hover_border(rim);
    }
    if look.checked {
        let dot = if look.disabled {
            t.colors.text_disabled
        } else {
            c.knob_on
        };
        let d = side * DOT;
        circle = circle.child(
            el().key("dot")
                .size(d, d)
                .radius(t.layout.radius_full)
                .fill(dot),
        );
    }
    let circle = crate::focus::ring(t, circle);
    if look.shown == State::Focus {
        circle.outline(
            crate::focus::width(t),
            crate::focus::offset(t),
            crate::focus::color(t),
        )
    } else {
        circle
    }
}

// Why: a described option stays inside the pointer row height (N9): the
// description is set in the kit's small step at its own size as the line
// height, under the label with no gap, as rune-kit's own radio sets it.
const fn description_style(t: &Tokens) -> TextStyle {
    let small = t.kit.ty.small;
    TextStyle {
        line_height: small.size,
        ..small
    }
}

pub(super) fn build<S: 'static>(
    t: &Tokens,
    (label, description): (&str, Option<&str>),
    look: Look,
    on_select: impl Fn(&mut S) + 'static,
) -> El {
    let c = &t.kit.c;
    let s = &t.layout.space;
    let (ink, quiet) = if look.disabled {
        (t.colors.text_disabled, t.colors.text_disabled)
    } else {
        (c.text_base, TextRole::Meta.ink(t))
    };
    let mut words = col().key("text").shrink().child(
        text(label.to_owned())
            .key("label")
            .font(TextRole::Body.style(t, SizeClass::Regular))
            .color(ink),
    );
    if let Some(d) = description {
        words = words.child(
            text(d.to_owned())
                .key("description")
                .font(description_style(t))
                .color(quiet)
                .wrap(),
        );
    }
    let root = row()
        .role("radio")
        .label(label.to_owned())
        .description(description.unwrap_or_default().to_owned())
        .gap(s.xs)
        .center_y()
        .child(control(t, look).a11y_hidden())
        .child(words.a11y_hidden())
        .focusable(!look.disabled)
        .focus_selected(look.checked)
        .disabled(look.disabled);
    if look.disabled {
        root
    } else {
        crate::motion::pressable(t, root.on_press(on_select))
    }
}
