//! One item's row: its label with the characters the query matched set in
//! the strong weight, its hint in the meta role, and a neutral "Current"
//! chip on what is chosen now. A file's label is its path, cut in the
//! middle when long so its first folder and its last two segments stay. The
//! active row takes the selection fill and nothing else.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, icon, row, text};
use systemprompt_ui_components::typography::{self, TextRole};

use super::PickerItem;
use super::strings::PickWords;

#[must_use]
pub(crate) fn option_key(picker: &str, id: &str) -> String {
    format!("{picker}-option-{id}")
}

// Why: the row's height: the palette's dense 32 pt row (the space scale's
// extra-large step) on a pointer, the touch target at Compact, and never
// less than the label's line with a step above and below, so a larger font
// grows every row (the list is virtual and needs one height) rather than
// drawing one row's text over the next.
pub(crate) fn row_height(t: &Tokens, size: SizeClass) -> f32 {
    let base = if size.is_compact() {
        crate::frame::hit_target(t, size)
    } else {
        t.layout.space.xl
    };
    let line = t
        .layout
        .space
        .xxs
        .mul_add(2.0, TextRole::Body.style(t, size).line_height);
    base.max(line)
}

// Why: the model modal's row at Regular and Wide is the roomier 40 pt
// (the space scale's double-extra-large step), so a name and its tags
// breathe; every other picker keeps the palette's dense row.
pub(crate) fn line_height(t: &Tokens, size: SizeClass, modal: bool) -> f32 {
    let dense = row_height(t, size);
    if modal {
        dense.max(t.layout.space.xxl)
    } else {
        dense
    }
}

// Why: the marker a cut path shows for the folders it leaves out.
const CUT: &str = "\u{2026}/";

/// A path as a row shows it, and where each of its characters went.
#[derive(Debug)]
pub struct Cut {
    pub shown: String,
    head: usize,
    tail: usize,
}

impl Cut {
    // Why: where the path's character at `at` is drawn, if it is drawn.
    #[must_use]
    pub fn place(&self, at: usize) -> Option<usize> {
        if at < self.head {
            Some(at)
        } else if at >= self.tail {
            Some(self.head + CUT.chars().count() + at - self.tail)
        } else {
            None
        }
    }
}

// Why: a long path keeps its first folder and its last two segments, so
// the folder and the name that tell two files apart stay in view.
#[must_use]
pub fn truncate_middle(path: &str) -> Cut {
    let parts: Vec<&str> = path.split('/').collect();
    let whole = path.chars().count();
    if parts.len() <= 3 {
        return Cut {
            shown: path.to_owned(),
            head: whole,
            tail: whole,
        };
    }
    let kept = parts[parts.len() - 2..].join("/");
    let head = parts[0].chars().count() + 1;
    Cut {
        shown: format!("{}/{CUT}{kept}", parts[0]),
        head,
        tail: whole - kept.chars().count(),
    }
}

fn label(t: &Tokens, size: SizeClass, words: &str, matched: &[usize]) -> El {
    let cut = truncate_middle(words);
    let hits: Vec<usize> = matched.iter().filter_map(|&i| cut.place(i)).collect();
    let mut runs: Vec<(String, bool)> = Vec::new();
    for (i, c) in cut.shown.chars().enumerate() {
        let hit = hits.contains(&i);
        match runs.last_mut() {
            Some((run, h)) if *h == hit => run.push(c),
            _ => runs.push((c.to_string(), hit)),
        }
    }
    row()
        .a11y_hidden()
        .shrink()
        .min_w(t.layout.space.none)
        .children(runs.into_iter().map(|(run, hit)| {
            let role = if hit {
                TextRole::BodyStrong
            } else {
                TextRole::Body
            };
            text(run).font(role.style(t, size)).color(t.kit.c.text_base)
        }))
}

pub(crate) fn item_row(
    (t, lang): (&Tokens, Locale),
    item: &PickerItem,
    matched: &[usize],
    size: SizeClass,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut r = row()
        .role("option")
        .label(item.label.clone())
        .description(item.hint.clone().unwrap_or_else(|| item.group.clone()))
        .w_full()
        .h(row_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover(k.c.hover)
        .child(label(t, size, &item.label, matched));
    r = r.child(row().grow(1.0));
    if let Some(hint) = &item.hint {
        r = r.child(
            typography::meta(t, size, hint.clone())
                .truncate()
                .shrink()
                .a11y_hidden(),
        );
    }
    if item.current {
        r = r.child(
            Chip::new("current", PickWords::Current.text(lang))
                .tone(ChipTone::Neutral)
                .size_class(size)
                .build(t)
                .a11y_hidden(),
        );
    }
    r
}

// Why: the model modal's row: the name with its matches, then its tags as
// quiet meta text on the same line, and a check on the current model in a
// slot every row keeps, so nothing shifts as it moves. The keyboard's
// active row is the fill (activate), the chosen one the check.
pub(crate) fn model_row(
    (t, lang): (&Tokens, Locale),
    item: &PickerItem,
    matched: &[usize],
    size: SizeClass,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mark = if item.current {
        icon(k.glyph.check, t.icons.sm)
            .key("current")
            .color(k.c.icon_accent)
            .a11y_hidden()
    } else {
        el().w(t.icons.sm).h(t.icons.sm).a11y_hidden()
    };
    let description = if item.current {
        format!("{}, {}", item.group, PickWords::Current.text(lang))
    } else {
        item.group.clone()
    };
    row()
        .role("option")
        .label(item.label.clone())
        .description(description)
        .w_full()
        .h(line_height(t, size, true))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .hover(k.c.hover)
        .child(label(t, size, &item.label, matched))
        .children(
            item.tag
                .iter()
                .chain(&item.tags)
                .enumerate()
                .map(|(i, tag)| {
                    typography::meta(t, size, tag.clone())
                        .key(format!("tag-{i}"))
                        .color(k.c.text_muted)
                        .a11y_hidden()
                }),
        )
        .child(row().grow(1.0))
        .child(mark)
}

pub(crate) fn option_row(
    tl: (&Tokens, Locale),
    item: &PickerItem,
    matched: &[usize],
    size: SizeClass,
    modal: bool,
) -> El {
    if modal {
        model_row(tl, item, matched, size)
    } else {
        item_row(tl, item, matched, size)
    }
}

// Why: the one selection style (N5), as the sidebar's selected row: the
// quiet selection fill, no edge rule, and the listbox's selected option.
pub(crate) fn activate(t: &Tokens, r: El) -> El {
    r.focus_selected(true).fill(t.colors.interaction_selected)
}

pub(crate) fn header(t: &Tokens, group: &str, size: SizeClass, modal: bool) -> El {
    let s = &t.layout.space;
    systemprompt_ui_components::theme::rune::col()
        .w_full()
        .h(line_height(t, size, modal))
        .px(s.sm)
        .pb(s.xxs)
        .justify_end()
        .a11y_hidden()
        .child(typography::meta(t, size, group.to_owned()))
}
