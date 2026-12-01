//! The frame's rows: the title row (the title, the lead line, the place in
//! the queue with its previous and next controls, the expand toggle), the
//! capped body that scrolls, the action row and the key hints.

use super::{FrameAction, FrameActionKind, FrameExpand, FrameQueue, KeyHint};
use crate::scroll::ScrollArea;
use crate::shortcut::{self, Platform};
use crate::size_class::SizeClass;
use crate::theme::Tokens;
use crate::theme::rune::{El, col, row};
use crate::typography;

// Why: one primary at most, the first one given; any later primary reads
// as a secondary, so the row never offers two filled answers.
pub(super) fn one_primary(actions: &mut [FrameAction]) {
    let mut seen = false;
    for a in actions.iter_mut() {
        if a.kind == FrameActionKind::Primary {
            if seen {
                a.kind = FrameActionKind::Secondary;
            }
            seen = true;
        }
    }
}

// Why: on a desktop the primary sits at the trailing edge, quiet actions
// first; on a phone the actions stack with the primary on top, under the
// thumb's first reach.
pub(super) fn ordered(mut actions: Vec<FrameAction>, size: SizeClass) -> Vec<FrameAction> {
    one_primary(&mut actions);
    if size.is_compact() {
        actions.sort_by_key(|a| a.kind);
    } else {
        actions.sort_by_key(|a| std::cmp::Reverse(a.kind));
    }
    actions
}

// Why: what the frame's title row carries: the title, the lead line under
// it, the place in the queue and the expand toggle.
pub(super) struct Heading {
    pub title: String,
    pub lead: Option<String>,
    pub queue: Option<FrameQueue>,
    pub expand: Option<FrameExpand>,
}

pub(super) fn title_row(t: &Tokens, key: &str, heading: Heading, size: SizeClass) -> El {
    let Heading {
        title,
        lead,
        queue,
        expand,
    } = heading;
    let s = &t.layout.space;
    let copy = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .gap(s.xxs)
        .child(
            typography::body_strong(t, size, title)
                .key(format!("{key}-title"))
                .role("heading")
                .level(2)
                .wrap()
                .w_full(),
        )
        .children(lead.map(|words| {
            typography::meta(t, size, words)
                .key(format!("{key}-lead"))
                .wrap()
                .w_full()
        }));
    let mut head = row()
        .key(format!("{key}-title-row"))
        .w_full()
        .gap(s.sm)
        .items_start()
        .child(copy);
    if let Some(q) = queue.filter(|q| q.of > 1) {
        head = head.child(
            row()
                .key(format!("{key}-queue"))
                .gap(s.xs)
                .center_y()
                .child(typography::meta(t, size, q.words).key(format!("{key}-place")))
                .child(q.previous.build(t, size))
                .child(q.next.build(t, size)),
        );
    }
    if let Some(e) = expand {
        head = head.child(e.toggle.build(t, size));
    }
    head
}

// Why: the body is capped so the conversation keeps most of the pane, and
// scrolls inside the cap; with no cap (expanded) it takes what it needs.
pub(super) fn body(t: &Tokens, key: &str, body: Vec<El>, cap: Option<f32>) -> El {
    let s = &t.layout.space;
    let inner = col()
        .key(format!("{key}-body"))
        .w_full()
        .gap(s.sm)
        .children(body);
    match cap {
        None => inner,
        Some(cap) => col()
            .key(format!("{key}-capped"))
            .w_full()
            .max_h(cap)
            .child(
                ScrollArea::new(format!("{key}-scroll"))
                    .child(inner)
                    .build(t),
            ),
    }
}

pub(super) fn actions(t: &Tokens, key: &str, actions: Vec<FrameAction>, size: SizeClass) -> El {
    let s = &t.layout.space;
    let built = ordered(actions, size).into_iter().map(|a| {
        let el = a.build(t, size);
        if size.is_compact() { el.w_full() } else { el }
    });
    let lane = if size.is_compact() {
        col().gap(s.xs)
    } else {
        row().gap(s.sm).center_y().justify_end()
    };
    lane.key(format!("{key}-actions")).w_full().children(built)
}

// Why: a desktop names the keys that answer the request on one quiet line
// under the actions; a phone has no keyboard to name, so it draws none.
// The line repeats the buttons' tooltips, so readers skip it.
pub(super) fn hints(t: &Tokens, key: &str, hints: &[KeyHint], size: SizeClass) -> Option<El> {
    if size.is_compact() || hints.is_empty() {
        return None;
    }
    let platform = Platform::current();
    let words: Vec<String> = hints
        .iter()
        .map(|h| format!("{} {}", shortcut::format(h.keys, platform), h.does))
        .collect();
    Some(
        typography::meta(t, size, words.join("   "))
            .key(format!("{key}-hints"))
            .truncate()
            .w_full()
            .a11y_hidden(),
    )
}
