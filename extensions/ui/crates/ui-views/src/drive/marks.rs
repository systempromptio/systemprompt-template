//! The small parts at a tree row's ends: the disclosure chevron that opens
//! a folder in place, and the mark that says how the entry stands against
//! the sync.

use std::f32::consts::FRAC_PI_2;

use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::indicators::StatusDot;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el, icon};

use super::model::{DriveEntry, EntrySync};
use super::row::target;
use super::strings::DrivePageWords as W;
use super::{Dispatch, DriveIntent, strings};

// Why: the chevron's box is the icon plus a small step, and the touch
// target on a compact width; a document keeps the same empty box, so names
// line up down the tree.
pub(super) fn disclosure<S: 'static>(
    t: &Tokens,
    entry: &DriveEntry,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let extent = if size.is_compact() {
        target(t, size)
    } else {
        t.icons.md + t.layout.space.xs
    };
    let slot = el().key("disclosure").size(extent, extent).center();
    if !(entry.kind.is_folder() && entry.has_children) {
        return slot.a11y_hidden();
    }
    let turn = if entry.expanded { 0.0 } else { -FRAC_PI_2 };
    let label = if entry.expanded {
        W::Collapse.text(locale)
    } else {
        W::Expand.text(locale)
    };
    let id = entry.id.clone();
    let chevron = icon(k.glyph.chevron_down, t.icons.md)
        .color(k.c.icon_muted)
        .rotate(turn)
        .rotate_motion(t.motion.disclosure)
        .a11y_hidden();
    // Why: not a tab stop of its own: in the roving tree Left and Right on
    // the row do what it does.
    k.interactive(
        slot.role("button")
            .label(label)
            .expanded(entry.expanded)
            .radius(k.radius.sm)
            .child(chevron),
    )
    .focusable(false)
    .on_press(move |state: &mut S| send(state, DriveIntent::ToggleFolder(id.clone())))
}

// Why: a row in sync says nothing; one moving shows a breathing dot, and a
// conflict or a failure says so in words in its tone, since a colour alone
// is no legend. The row's label carries the state for a screen reader.
pub(super) fn mark(t: &Tokens, sync: &EntrySync, (size, locale): (SizeClass, Locale)) -> El {
    let extent = t.layout.space.sm;
    let dot = |tone: Tone, pulse: bool| {
        StatusDot::new("sync", tone, strings::sync(locale, sync))
            .pulse(pulse)
            .build(t)
            .role("none")
            .a11y_hidden()
    };
    match sync {
        EntrySync::Synced | EntrySync::CloudOnly => {
            el().key("sync").size(extent, extent).a11y_hidden()
        },
        EntrySync::Syncing => dot(Tone::Info, true),
        EntrySync::Pending => dot(Tone::Neutral, false),
        EntrySync::Conflict => chip(t, W::Conflict.text(locale), ChipTone::Warning, size),
        EntrySync::Failed { .. } => chip(t, W::NotSynced.text(locale), ChipTone::Danger, size),
    }
}

// Why: a status word on a row is the kit's one chip, in the tone of the
// state it names.
pub(super) fn chip(t: &Tokens, words: &str, tone: ChipTone, size: SizeClass) -> El {
    Chip::new("sync", words)
        .tone(tone)
        .size_class(size)
        .build(t)
        .a11y_hidden()
}
