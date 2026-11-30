//! One item's row: its label with the characters the query matched set in
//! the strong weight, its hint in the meta role, and a neutral "Current"
//! chip on what is chosen now. A file's label is its path, cut in the
//! middle when long so its first folder and its last two segments stay. The
//! active row takes the selection fill and a rule down its leading edge. A
//! model's or a mode's label carries the matched id the composer's chip
//! carries for that choice, so choosing it flies the label to the chip.

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::layout::hairline;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, row, text};
use systemprompt_ui_components::typography::{self, TextRole};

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

// Why: the marker a cut path shows for the folders it leaves out.
const CUT: &str = "\u{2026}/";

/// A path as a row shows it, and where each of its characters went.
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

fn label(t: &Tokens, size: SizeClass, words: &str, matched: &[usize], chip: Option<String>) -> El {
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
    let r = row()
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
        .child(label(t, size, &item.label, matched, chip));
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
            Chip::new("current", strings::CURRENT)
                .tone(ChipTone::Neutral)
                .size_class(size)
                .build(t)
                .a11y_hidden(),
        );
    }
    r
}

// Why: the active row takes the selection fill and a rule of the accent
// down its leading edge, set off the text by the row's inset, and is the
// listbox's selected option.
pub fn activate(t: &Tokens, r: El) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    r.focus_selected(true)
        .fill(t.colors.interaction_selected)
        .child(
            el().key("active-rule")
                .pin(Some(s.none), Some(s.xs), None, Some(s.xs))
                .w(hairline(t))
                .radius(t.layout.radius_full)
                .fill(k.c.icon_accent)
                .a11y_hidden(),
        )
}

pub fn header(t: &Tokens, group: &str, size: SizeClass) -> El {
    let s = &t.layout.space;
    systemprompt_ui_components::theme::rune::col()
        .w_full()
        .h(row_height(t, size))
        .px(s.sm)
        .pb(s.xxs)
        .justify_end()
        .a11y_hidden()
        .child(typography::meta(t, size, group.to_owned()))
}
