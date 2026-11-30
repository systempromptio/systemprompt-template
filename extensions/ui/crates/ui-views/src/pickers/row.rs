//! One item's row: its label with the characters the query matched
//! emphasised, its hint, and "Current" on what is chosen now. The active
//! row takes the accent's subtle fill and a rule down its leading edge. A
//! model's or a mode's label carries the matched id the composer's chip
//! carries for that choice, so choosing it flies the label to the chip.

use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row, text};

use super::{PickerItem, PickerKind, strings};

// Why: the matched id shared by a chosen model's or mode's row label and
// the composer chip that shows it; no other picker flies to a chip.
#[must_use]
pub fn chip_match(kind: PickerKind, id: &str) -> Option<String> {
    match kind {
        PickerKind::Model => Some(format!("picker-chip/model/{id}")),
        PickerKind::Mode => Some(format!("picker-chip/mode/{id}")),
        _ => None,
    }
}

#[must_use]
pub fn option_key(picker: &str, id: &str) -> String {
    format!("{picker}-option-{id}")
}

// Why: the row's height: the palette's dense 32 pt row (the space scale's
// extra-large step) on a pointer, the touch target at Compact.
pub fn row_height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        crate::frame::hit_target(t, size)
    } else {
        t.layout.space.xl
    }
}

fn label(t: &Tokens, words: &str, matched: &[usize], chip: Option<String>) -> El {
    let k = &t.kit;
    let mut runs: Vec<(String, bool)> = Vec::new();
    for (i, c) in words.chars().enumerate() {
        let hit = matched.contains(&i);
        match runs.last_mut() {
            Some((run, h)) if *h == hit => run.push(c),
            _ => runs.push((c.to_string(), hit)),
        }
    }
    let r = row()
        .a11y_hidden()
        .children(runs.into_iter().map(|(run, hit)| {
            let (font, ink) = if hit {
                (k.ty.ui_medium, k.c.text_accent)
            } else {
                (k.ty.ui, k.c.text_base)
            };
            text(run).font(font).color(ink)
        }));
    match chip {
        Some(id) => r.matched(id).matched_motion(t.motion.morph),
        None => r,
    }
}

pub fn item_row(
    t: &Tokens,
    kind: PickerKind,
    item: &PickerItem,
    matched: &[usize],
    size: SizeClass,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let chip = if item.current {
        None
    } else {
        chip_match(kind, &item.id)
    };
    let mut r = row()
        .role("option")
        .label(item.label.clone())
        .description(item.hint.clone().unwrap_or_else(|| item.group.clone()))
        .w_full()
        .h(row_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(k.radius.md)
        .hover(k.c.hover)
        .child(label(t, &item.label, matched, chip));
    r = r.child(row().grow(1.0));
    if let Some(hint) = &item.hint {
        r = r.child(
            text(hint.clone())
                .font(k.ty.small)
                .color(k.c.text_muted)
                .truncate()
                .shrink()
                .a11y_hidden(),
        );
    }
    if item.current {
        r = r.child(
            text(strings::CURRENT)
                .key("current")
                .font(k.ty.small_medium)
                .color(k.c.text_accent)
                .a11y_hidden(),
        );
    }
    r
}

// Why: the active row takes the accent's subtle fill and a rule of the
// accent down its leading edge, and is the listbox's selected option.
pub fn activate(t: &Tokens, r: El) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    r.focus_selected(true).fill(t.colors.accent_subtle).child(
        el().key("active-rule")
            .pin(Some(s.none), Some(s.xs), None, Some(s.xs))
            .w(hairline(t))
            .radius(t.layout.radius_full)
            .fill(k.c.icon_accent)
            .a11y_hidden(),
    )
}

pub fn header(t: &Tokens, group: &str, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    systemprompt_ui_components::theme::rune::col()
        .w_full()
        .h(row_height(t, size))
        .px(s.sm)
        .pb(s.xxs)
        .justify_end()
        .a11y_hidden()
        .child(
            text(group.to_owned())
                .font(k.ty.small_medium)
                .color(k.c.text_muted),
        )
}
