//! A labelled set of choices drawn as radio rows: one row a touch target
//! tall at Compact, the picked one marked, each pick an intent the host
//! saves at once.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row, text};

use super::{Dispatch, SettingsIntent};
use crate::governance::touch_height;

fn dot(t: &Tokens, key: String, selected: bool) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    el().key(key)
        .size(s.sm, s.sm)
        .radius(t.layout.radius_full)
        .border(
            t.icons.stroke,
            if selected {
                k.c.bg_accent
            } else {
                k.c.border_strong
            },
        )
        .fill(if selected {
            k.c.bg_accent
        } else {
            k.c.layer_01
        })
        .motion(t.motion.control)
        .a11y_hidden()
}

// Why: a labelled set of choices, each the words a row shows and the
// intent its pick sends, kept together so the builder takes one value.
pub(super) struct Choices<'a> {
    pub key: &'a str,
    pub label: &'a str,
    pub options: Vec<(String, SettingsIntent)>,
    pub selected: Option<usize>,
}

pub(super) fn choices<S: 'static>(
    t: &Tokens,
    set: Choices<'_>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let Choices {
        key,
        label,
        options,
        selected,
    } = set;
    let k = &t.kit;
    let s = &t.layout.space;
    let rows = options.into_iter().enumerate().map(|(i, (words, intent))| {
        let on = selected == Some(i);
        let item = row()
            .key(format!("{key}-{i}"))
            .role("radio")
            .label(words.clone())
            .checked(on)
            .focusable(true)
            .w_full()
            .min_h(touch_height(t, size))
            .px(s.sm)
            .gap(s.sm)
            .center_y()
            .radius(k.radius.md)
            .hover_fill(k.c.hover)
            .on_press(move |st: &mut S| send(st, intent.clone()))
            .child(dot(t, format!("{key}-{i}-dot"), on))
            .child(
                text(words)
                    .font(k.ty.ui)
                    .color(k.c.text_base)
                    .grow(1.0)
                    .a11y_hidden(),
            );
        k.interactive(item)
            .focus_ring(s.xxs, s.none, k.c.border_focus)
    });
    col()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(s.xxs)
        .focus_group()
        .child(
            text(label.to_owned())
                .key(format!("{key}-label"))
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .a11y_hidden(),
        )
        .children(rows)
}
