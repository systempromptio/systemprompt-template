//! A labelled set of choices drawn as radio rows: one row a touch target
//! tall at Compact, the picked one marked, each pick a value the host
//! saves at once. A row may carry one line saying what the choice does.
//! A set without such lines sits on one line at Regular and Wide, each
//! option as wide as its words, so a three-way pick is one compact row.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::layout::row_height;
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
// `label` names the group to assistive technology and, where it is shown,
// is drawn as a regular field label under the card's title.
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
    group(t, set, &[], size, (send, true))
}

// Why: the card's title is this set's only heading, so the field label is
// not drawn a second time.
pub(super) fn bare<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    set: Choices<'_, I>,
    about: &[&'static str],
    size: SizeClass,
    send: fn(&mut S, I),
) -> El {
    group(t, set, about, size, (send, false))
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
    group(t, set, about, size, (send, true))
}

fn option<S: 'static>(
    t: &Tokens,
    (key, i, on): (&str, usize, bool),
    (words, line): (String, Option<&'static str>),
    (size, inline): (SizeClass, bool),
    pick: impl Fn(&mut S) + 'static,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let text = col()
        .gap(s.xxs)
        .child(typography::body(t, size, words.clone()).a11y_hidden())
        .children(line.map(|l| typography::meta(t, size, l).wrap().a11y_hidden()));
    // Why: with a second line the dot sits beside the first, not between
    // the two; a one-line option centres it.
    let mark = col()
        .pt(if line.is_some() { s.xxs } else { s.none })
        .child(dot(t, format!("{key}-{i}-dot"), on));
    let mut item = row()
        .key(format!("{key}-{i}"))
        .role("radio")
        .label(words)
        .checked(on)
        .focusable(true)
        .min_h(if inline {
            row_height(t, size)
        } else {
            touch_height(t, size)
        })
        .px(s.sm)
        .gap(s.sm)
        .radius(t.layout.control_radius)
        .hover_fill(k.c.hover)
        .on_press(pick)
        .child(mark);
    item = if inline {
        item.center_y().child(text)
    } else if line.is_some() {
        item.w_full().center_y().child(text.grow(1.0).min_w(s.none))
    } else {
        item.w_full().center_y().child(text.grow(1.0))
    };
    if let Some(l) = line {
        item = item.description(l.to_owned());
    }
    // Why: the one selection treatment of every settings list: the
    // selection fill behind the picked option as well as its filled dot.
    if on {
        item = item
            .fill(t.colors.interaction_selected)
            .focus_selected(true);
    }
    k.interactive(item)
        .focus_ring(s.xxs, s.none, k.c.border_focus)
}

fn group<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    set: Choices<'_, I>,
    about: &[&'static str],
    size: SizeClass,
    (send, shown): (fn(&mut S, I), bool),
) -> El {
    let Choices {
        key,
        label,
        options,
        selected,
    } = set;
    let s = &t.layout.space;
    let inline = !size.is_compact() && about.iter().all(|l| l.is_empty());
    let items: Vec<El> = options
        .into_iter()
        .enumerate()
        .map(|(i, (words, value))| {
            let line = about.get(i).copied().filter(|l| !l.is_empty());
            option(
                t,
                (key, i, selected == Some(i)),
                (words, line),
                (size, inline),
                move |st: &mut S| send(st, value.clone()),
            )
        })
        .collect();
    let options = if inline {
        row()
            .key(format!("{key}-options"))
            .w_full()
            .flex_wrap()
            .gap(s.xs)
            .center_y()
            .children(items)
    } else {
        col()
            .key(format!("{key}-options"))
            .w_full()
            .gap(s.xxs)
            .children(items)
    };
    let heading = shown.then(|| {
        typography::meta(t, size, label.to_owned())
            .key(format!("{key}-label"))
            .a11y_hidden()
    });
    col()
        .key(key.to_owned())
        .role("radiogroup")
        .label(label.to_owned())
        .w_full()
        .gap(s.xs)
        .focus_group()
        .children(heading)
        .child(options)
}
