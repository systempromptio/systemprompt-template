//! One inbox row: the notice's type glyph in one compact leading slot with
//! the unread dot as a badge on its top trailing corner, the title with its age
//! on the same line at the trailing edge, the preview under it. An unread row's
//! title is strong and its preview reads at full ink; a read row's title is
//! regular and its preview muted. The row says unread in its label, so the dot
//! is never the only sign. A mark in flight draws the row read at once with a
//! quiet "Saving" in place of its age; a mark the instance refused draws it as
//! it was, with "Not saved", undoing what the press drew.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::layout::edge_rule;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::reference::reference_row;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, col, el, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::{focus, glyphs, typography};

use super::strings::{self, NoticeWords as W, word};
use super::{Dispatch, Notice, NoticeMark, NotificationIntent, Subject, age};
use crate::governance::{ago_in, two_line_height};

// Why: where a row's title starts, measured from the row's leading edge:
// the row's inset, the glyph (the dot overlays its corner and takes no
// width) and the gap to the copy. The reference chips and Show older start
// there too, so they stand under the titles they belong to.
pub(super) const fn title_inset(t: &Tokens) -> f32 {
    let s = &t.layout.space;
    s.sm + t.icons.sm + s.sm
}

fn glyph_of(subject: &Subject) -> &'static Icon {
    match subject {
        Subject::Session(_) => &glyphs::CHAT,
        Subject::Approval(_) => &glyphs::SHIELD_CHECK,
        Subject::Document(_) => &kit_glyphs::FILE,
        Subject::Feed => &glyphs::INBOX,
    }
}

fn lead(t: &Tokens, notice: &Notice, key: &str, (unread, inner): (bool, bool)) -> El {
    let s = &t.layout.space;
    let k = &t.kit;
    // Why: the dot is a badge on the glyph's top trailing corner: drawn
    // after the glyph so it sits over it, pulled back by its own width so it
    // takes none, so the glyph and dot are one slot and every title starts
    // at the same edge, read or unread (a read row's dot is unfilled).
    let dot = el()
        .key(format!("{key}-unread"))
        .size(s.xs, s.xs)
        .ml(-s.xs)
        .self_start()
        .radius(t.layout.radius_full)
        .a11y_hidden();
    let dot = if unread { dot.fill(k.c.bg_accent) } else { dot };
    let mark = notice.from.actor.as_ref().filter(|_| !inner).map_or_else(
        || {
            icon(glyph_of(&notice.subject), t.icons.sm)
                .key(format!("{key}-glyph"))
                .color(k.c.icon_muted)
                .a11y_hidden()
        },
        |actor| {
            row().key(format!("{key}-avatar")).a11y_hidden().child(
                Avatar::new(actor.key.clone(), actor.name.clone())
                    .side(t.icons.sm)
                    .build(t),
            )
        },
    );
    row()
        .key(format!("{key}-lead"))
        .center_y()
        .a11y_hidden()
        .child(mark)
        .child(dot)
}

fn copy(
    t: &Tokens,
    notice: &Notice,
    key: &str,
    (size, unread, l): (SizeClass, bool, Locale),
    (when, inner): (String, bool),
) -> El {
    let s = &t.layout.space;
    let title = if unread {
        typography::body_strong(t, size, notice.title.clone())
    } else {
        typography::body(t, size, notice.title.clone())
    }
    .key(format!("{key}-title"))
    .truncate()
    .grow(1.0)
    .shrink()
    .min_w(s.none)
    .a11y_hidden();
    let preview = typography::meta(t, size, notice.body.clone());
    let preview = if unread {
        preview.color(t.kit.c.text_base)
    } else {
        preview
    };
    // Why: the age shares the title's line and sits on its bottom edge, the
    // nearest the layout comes to its baseline.
    let line = row()
        .key(format!("{key}-line"))
        .w_full()
        .gap(s.sm)
        .items_end()
        .child(title)
        .children((!inner).then(|| {
            typography::meta(
                t,
                size,
                word(l, strings::source(notice.from.source)).to_owned(),
            )
            .key(format!("{key}-source"))
            .a11y_hidden()
        }))
        .child(
            typography::meta(t, size, when)
                .key(format!("{key}-age"))
                .a11y_hidden(),
        );
    col()
        .key(format!("{key}-copy"))
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(line)
        .child(preview.key(format!("{key}-body")).truncate().a11y_hidden())
}

pub(super) fn notice_row<S: 'static>(
    t: &Tokens,
    notice: &Notice,
    mark: NoticeMark,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    notice_row_in(t, notice, mark, (size, l, false), send)
}

// Why: inside a group the row names only its item; the group already says
// who acted, what kind and where it came from.
pub(super) fn item_row<S: 'static>(
    t: &Tokens,
    notice: &Notice,
    mark: NoticeMark,
    (size, l): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let mut item = notice.clone();
    if !notice.from.item.trim().is_empty() {
        item.title.clone_from(&notice.from.item);
    }
    notice_row_in(t, &item, mark, (size, l, true), send)
}

fn notice_row_in<S: 'static>(
    t: &Tokens,
    notice: &Notice,
    mark: NoticeMark,
    (size, l, inner): (SizeClass, Locale, bool),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    // Why: a mark in flight is drawn done; a refused one shows the row as
    // the instance still holds it, which is the notice's own state.
    let unread = notice.unread && mark != NoticeMark::Marking;
    let s = &t.layout.space;
    let key = format!("notice-{}", notice.id.as_str());
    let id = notice.id.clone();
    let when = match mark {
        NoticeMark::Settled => ago_in(l, age(notice.ago)),
        NoticeMark::Marking => word(l, W::Marking).to_owned(),
        NoticeMark::Refused => word(l, W::MarkRefused).to_owned(),
    };
    let item = row()
        .key(key.clone())
        .role("button")
        .label(strings::row_label(l, &notice.title, unread))
        .description(format!("{}, {when}", notice.body))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.layout.control_radius)
        .on_press(move |state: &mut S| send(state, NotificationIntent::Open(id.clone())))
        .child(lead(t, notice, &key, (unread, inner)))
        .child(copy(t, notice, &key, (size, unread, l), (when, inner)));
    // Why: the kit's state ladder and the one ring, sitting on the row's
    // edge as the list row's does, so it never overlaps a neighbour.
    let item = k
        .interactive(item)
        .focus_ring(focus::width(t), s.none, focus::color(t));
    let said = format!("{}\n{}", notice.title, notice.body);
    match reference_row(
        t,
        (&key, &said),
        size,
        (send, NotificationIntent::OpenReference),
    ) {
        Some(chips) => col()
            .key(format!("{key}-with-refs"))
            .w_full()
            .gap(s.xxs)
            .child(item)
            .child(chips.pl(title_inset(t))),
        None => item,
    }
}

// Why: a day's name starts at the rows' own inset, over the unread dots,
// so the list reads as one block from the page title's edge.
pub(super) fn day_heading(t: &Tokens, size: SizeClass, key: String, words: &str) -> El {
    typography::caption(t, size, words.to_owned())
        .key(key)
        .role("heading")
        .level(2)
        .label(words.to_owned())
        .pl(t.layout.space.sm)
        .pt(t.layout.space.sm)
        .pb(t.layout.space.xxs)
        .truncate()
}

// Why: the hairline runs the row's whole width, dot and glyph included,
// so the leading column reads as part of the list and not outside it.
pub(super) fn divided(t: &Tokens, group: &str, rows: Vec<El>) -> Vec<El> {
    let mut out = Vec::with_capacity(rows.len() * 2);
    for (i, r) in rows.into_iter().enumerate() {
        if i > 0 {
            out.push(
                row()
                    .key(format!("{group}-rule-{i}"))
                    .w_full()
                    .child(edge_rule(t, format!("{group}-rule-{i}-line"))),
            );
        }
        out.push(r);
    }
    out
}
