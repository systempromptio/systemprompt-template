//! One entry of the Drive tree: the disclosure chevron for a folder, the
//! kind glyph and the name (the pair that flies to the preview header when a
//! document opens), the access chip where the model has one, the modified
//! time relative, and the sync state as a small mark. The row and its
//! skeleton share [`frame`], so a skeleton swapped for the row moves nothing.

use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{
    El, Icon, Key, KeyEvent, Transition, col, el, icon, row, text,
};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::marks::{disclosure, mark};
use super::model::{DriveEntry, EntryKind, EntrySync};
use super::preview::{PREVIEW_HEADING_KEY, preview_match};
use super::{Dispatch, DriveIntent, strings};
use crate::look;

// Why: one indent step per tree level, the space scale's medium step, so a
// child's glyph sits under its parent's name.
fn indent(t: &Tokens) -> f32 {
    t.layout.space.md
}

// Why: touch size classes take max(theme value, 44 pt), as the frame's rows do.
const TOUCH: f32 = 44.0;

// Why: the kit list row's two heights: at Compact a row reads as two lines
// (the name over its time and access), so it is the tall row; elsewhere it
// is the one-line row.
#[must_use]
pub fn height(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        t.layout.row_tall.max(TOUCH)
    } else {
        t.layout.min_hit_target
    }
}

// Why: the touch target of a control in a row, which is not the row.
#[must_use]
pub fn target(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        size.row_height(t).max(TOUCH)
    } else {
        size.row_height(t)
    }
}

#[must_use]
pub fn entry_key(id: &str) -> String {
    format!("entry-{id}")
}

pub(super) fn frame(t: &Tokens, key: String, depth: u32, size: SizeClass) -> El {
    let s = &t.layout.space;
    let depth = u16::try_from(depth).unwrap_or(u16::MAX);
    row()
        .key(key)
        .w_full()
        .min_h(height(t, size))
        .pl(s.xs + indent(t) * f32::from(depth))
        .pr(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(t.kit.radius.md)
}

pub(super) const fn glyph(kind: EntryKind, open: bool) -> &'static Icon {
    match kind {
        EntryKind::Folder if open => &glyphs::FOLDER_OPEN,
        EntryKind::Folder => &glyphs::FOLDER,
        EntryKind::Markdown | EntryKind::Text => &glyphs::FILE_TEXT,
        EntryKind::Code => &glyphs::FILE_CODE,
        EntryKind::Image => &glyphs::FILE_IMAGE,
        EntryKind::Other => &glyphs::FILE,
    }
}

// Why: the glyph and the name as one element, so a document's open is one
// flight. It carries the shared id only while its document is not open:
// Rune flies an element when the one holding the id leaves in the same
// commit as its twin mounts in the preview header.
// Why: a file name keeps both ends when it is cut, so its extension still
// reads.
// Why: the preview's header wraps the name to a second line in a narrow
// panel; a row cuts it in the middle.
pub(super) fn ident(
    t: &Tokens,
    name: &str,
    kind: EntryKind,
    (open, wrap): (bool, bool),
    size: SizeClass,
) -> El {
    let k = &t.kit;
    let words = text(name.to_owned())
        .font(TextRole::Body.style(t, size))
        .color(k.c.text_base)
        .shrink()
        .min_w(t.layout.space.none)
        .a11y_hidden();
    let words = if wrap {
        words.wrap().max_lines(2)
    } else {
        words.truncate_middle()
    };
    row()
        .gap(t.layout.space.xs)
        .center_y()
        .shrink()
        .min_w(t.layout.space.none)
        .child(
            icon(glyph(kind, open), t.icons.md)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        )
        .child(words)
}

pub(super) fn entry<S: 'static>(
    t: &Tokens,
    entry: &DriveEntry,
    (selected, stagger): (bool, Option<usize>),
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = entry.id.as_str();
    let folder = entry.kind.is_folder();
    let mut root = frame(t, entry_key(id), entry.depth, size)
        .role("treeitem")
        .label(entry.name.clone())
        .description(describe(entry))
        .level(entry.depth + 1)
        .focus_selected(selected)
        .motion(t.motion.disclosure);
    if folder && entry.has_children {
        root = root.expanded(entry.expanded);
    }
    if selected {
        root = root
            .fill(t.colors.interaction_selected)
            .child(selection_rule(t));
    }
    root = root.child(disclosure(t, entry, size, send));
    let open = folder && entry.expanded;
    let mut name = ident(t, &entry.name, entry.kind, (open, false), size);
    name = if selected && !folder {
        name.key("ident-open")
            .transition(Transition::opacity())
            .transition_motion(t.motion.reflow, t.motion.reflow)
    } else if folder {
        name.key("ident")
    } else {
        name.key("ident")
            .matched(preview_match(id))
            .matched_motion(t.motion.morph)
    };
    let ago = strings::ago(entry.modified.ago_ms);
    if size.is_compact() {
        let meta = entry
            .access
            .as_ref()
            .map_or_else(|| ago.clone(), |a| format!("{ago}, {a}"));
        root = root.child(
            col()
                .key("ident-slot")
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(name)
                .child(
                    text(meta)
                        .key("modified")
                        .font(look::tabular(TextRole::Meta.style(t, size)))
                        .color(k.c.text_muted)
                        .pl(t.icons.md + s.xs)
                        .truncate()
                        .a11y_hidden(),
                ),
        );
    } else {
        root = root.child(
            row()
                .key("ident-slot")
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .child(name),
        );
        if let Some(access) = &entry.access {
            root = root.child(
                Chip::new("access", access.clone())
                    .size_class(size)
                    .build(t)
                    .a11y_hidden(),
            );
        }
        root = root.child(
            text(ago)
                .key("modified")
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(k.c.text_muted)
                .a11y_hidden(),
        );
    }
    root = root.child(mark(t, &entry.sync, size));
    if let Some(i) = stagger {
        // Why: a child revealed by an open fades in after its elder
        // siblings, a step apart and never past the theme's cap.
        root = root
            .transition(Transition::opacity())
            .transition_motion(t.motion.disclosure, t.motion.reflow)
            .enter_delay(t.motion.stagger.delay(i));
    }
    let keys = entry.clone();
    let target = entry.id.clone();
    let root = k
        .interactive(root.focusable(true))
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        )
        .on_key(move |state: &mut S, ev: &KeyEvent, _| disclose(state, ev, &keys, send));
    root.on_press_tx(move |state: &mut S, tx| {
        send(state, DriveIntent::Open(target.clone()));
        // Why: a document opens its preview and the reader lands on its
        // heading; a folder opens in the list, so focus stays on the tree.
        if !folder {
            let ring = tx.focus_visible();
            tx.focus_when_shown(PREVIEW_HEADING_KEY, ring);
        }
    })
}

fn describe(entry: &DriveEntry) -> String {
    let mut parts = vec![
        strings::kind(entry.kind).to_owned(),
        strings::modified(&entry.modified.absolute),
        strings::sync(&entry.sync).to_owned(),
    ];
    if let Some(access) = &entry.access {
        parts.push(access.clone());
    }
    if let EntrySync::Failed { cause } = &entry.sync {
        parts.push(crate::transcript::explain(cause, strings::NEXT_SYNC));
    }
    parts.join(", ")
}

// Why: Right opens a shut folder and Left shuts an open one, as a tree view
// does; Up and Down are the tree's focus group, Enter is the press.
fn disclose<S>(state: &mut S, ev: &KeyEvent, entry: &DriveEntry, send: Dispatch<S>) -> bool {
    let wants = match ev.key {
        Key::Right => !entry.expanded,
        Key::Left => entry.expanded,
        _ => return false,
    };
    if entry.kind.is_folder() && entry.has_children && wants {
        send(state, DriveIntent::ToggleFolder(entry.id.clone()));
        return true;
    }
    false
}

// Why: The kit list row's selected rule on the leading edge, inset from the
// top and bottom; the kit keeps its own private, so it is drawn here to the
// same measure (a kit request in the hand-off).
pub(crate) fn selection_rule(t: &Tokens) -> El {
    let s = &t.layout.space;
    el().key("selection-rule")
        .pin(Some(s.none), Some(s.xs), None, Some(s.xs))
        .w(systemprompt_ui_components::focus::width(t))
        .radius(t.layout.radius_full)
        .fill(t.kit.c.bg_accent)
        .a11y_hidden()
}
