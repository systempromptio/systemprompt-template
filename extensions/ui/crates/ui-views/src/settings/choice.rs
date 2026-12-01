//! A labelled set of choices drawn as radio rows: one row a touch target
//! tall at Compact, the picked one marked, each pick a value the host
//! saves at once. A row may carry one line saying what the choice does.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use crate::governance::touch_height;

pub(super) fn dot(t: &Tokens, key: String, selected: bool) -> El {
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
        .a11y_hidden()
}

// Why: a labelled set of choices, each the words a row shows and the
// value its pick sends, kept together so the builder takes one value.
pub(super) struct Choices<'a, I> {
    pub key: &'a str,
    pub label: &'a str,
    pub options: Vec<(String, I)>,
    pub selected: Option<usize>,
}

pub(super) fn choices<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    set: Choices<'_, I>,
    size: SizeClass,
    send: fn(&mut S, I),
) -> El {
    described(t, set, &[], size, send)
}

// Why: `about` holds one line per option, in the options' order; an option
// without one shows its words alone.
pub(super) fn described<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    set: Choices<'_, I>,
    about: &[&'static str],
    size: SizeClass,
    send: fn(&mut S, I),
) -> El {
    let Choices {
        key,
        label,
        options,
        selected,
    } = set;
    let k = &t.kit;
    let s = &t.layout.space;
    let rows = options.into_iter().enumerate().map(|(i, (words, value))| {
        let on = selected == Some(i);
        let line = about.get(i).copied().filter(|l| !l.is_empty());
        let text = col()
            .grow(1.0)
            .gap(s.xxs)
            .child(typography::body(t, size, words.clone()).a11y_hidden())
            .children(line.map(|l| typography::meta(t, size, l).a11y_hidden()));
        let mut item = row()
            .key(format!("{key}-{i}"))
            .role("radio")
            .label(words)
            .checked(on)
            .focusable(true)
            .w_full()
            .min_h(touch_height(t, size))
            .px(s.sm)
            .gap(s.sm)
            .center_y()
            .radius(t.layout.control_radius)
            .hover_fill(k.c.hover)
            .on_press(move |st: &mut S| send(st, value.clone()))
            .child(dot(t, format!("{key}-{i}-dot"), on))
            .child(text);
        if let Some(l) = line {
            item = item.description(l.to_owned());
        }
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
            typography::body_strong(t, size, label.to_owned())
                .key(format!("{key}-label"))
                .a11y_hidden(),
        )
        .children(rows)
}
