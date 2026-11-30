//! Keycaps: each key of a binding written `Cmd+K` in the mono face at the
//! small size, in a hairline box, and a row of key hints. The kit's palette
//! draws the same chips but keeps them private (listed in the hand-off).

use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextStyle, el, row, text};

const JOIN: char = '+';

pub fn keycaps(t: &Tokens, binding: &str) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let font = TextStyle {
        size: k.ty.small.size,
        line_height: k.ty.small.line_height,
        ..k.ty.mono
    };
    row()
        .gap(s.xxs)
        .a11y_hidden()
        .children(binding.split(JOIN).map(|key| {
            el().px(s.xxs)
                .radius(k.radius.sm)
                .border(edge(t), k.c.border_base)
                .fill(k.c.layer_01)
                .child(text(key.to_owned()).font(font).color(k.c.text_muted))
        }))
}

// Why: the keys that act here, each a keycap and a word; hidden from the
// accessibility tree, since each control already names its key.
pub fn key_hints(t: &Tokens, hints: &[(&str, &str)]) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key("key-hints")
        .gap(s.md)
        .center_y()
        .a11y_hidden()
        .children(hints.iter().map(|(key, what)| {
            row().gap(s.xxs).center_y().child(keycaps(t, key)).child(
                text((*what).to_owned())
                    .font(k.ty.small)
                    .color(k.c.text_muted),
            )
        }))
}
