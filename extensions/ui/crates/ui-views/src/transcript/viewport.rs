//! The transcript's scroll viewport: a virtual list of rows that builds only
//! the rows near the view, opens at the end, follows the end while the reader
//! is there and holds the reading position when they scroll up, with a way
//! back down that says how much is waiting.

use std::borrow::Cow;

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, ScrollSpec, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::rows::RowKind;
use super::state::Load;
use super::strings::{self, TranscriptWords as W};
use super::{
    TranscriptHost, TranscriptIntent, TranscriptState, message, row as entry, states, stream_line,
};
use crate::governance::stale_line;
use crate::look;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;

// Why: viewports of rows kept mounted on each side, and how near the
// mounted window's end the viewport comes before it moves (Rune's default
// edge for virtual rows).
const TAB_OVERSCAN: f32 = 4.0;
const TAB_EDGE: f32 = 1.75;

pub const TRANSCRIPT_KEY: &str = "transcript";

// Why: a first guess at an unvisited row's height, in tall rows; Rune
// corrects it on measure and keeps the visible row in place while it does.
const ESTIMATE_IN_ROWS: f32 = 2.0;

pub fn transcript<S: 'static>(
    t: &'static Tokens,
    state: &TranscriptState,
    host: TranscriptHost<S>,
    size: SizeClass,
) -> El {
    let l = state.locale;
    let pane = col()
        .key("transcript-pane")
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none);
    let body = match &state.load {
        Load::Loading => states::loading(t, state, size),
        Load::Failed { cause } if state.rows.is_empty() => {
            states::failed(t, (l, cause), size, host.send)
        },
        Load::Offline if state.rows.is_empty() => stream_line::offline(t, l, size),
        Load::Refused { cause } if state.rows.is_empty() => {
            stream_line::refused(t, (l, cause), size)
        },
        _ => list(t, state, host, size),
    };
    // Why: being offline is said once, in the composer's place (a dock
    // notice the host holds); the rows kept are drawn with no strip.
    let pane = match &state.load {
        Load::Stale { since, cause } => pane.child(
            col()
                .key("transcript-stale-column")
                .w_full()
                .px(t.layout.space.sm)
                .child(stale_line(t, "transcript-stale", *since, cause, size)),
        ),
        other => pane.children(stream_line::strip(t, (l, other), size, host.send)),
    };
    pane.child(body)
}

fn list<S: 'static>(
    t: &'static Tokens,
    state: &TranscriptState,
    host: TranscriptHost<S>,
    size: SizeClass,
) -> El {
    let TranscriptHost { read, write, send } = host;
    let l = state.locale;
    let s = &t.layout.space;
    // Why: one space step clear of the header above the first row and of
    // the docked composer below the last, so text never runs into either;
    // the viewport's edge fade carries rows out of sight at both ends.
    let rows = col()
        .key("transcript-rows")
        .w_full()
        .pt(s.md)
        .pb(s.md)
        .growth(look::still_growth(t))
        .virtual_rows(
            state.rows.len(),
            t.layout.row_tall * ESTIMATE_IN_ROWS,
            move |s: &S, i| {
                Cow::Borrowed(read(s).rows.rows.get(i).map_or("", |row| row.key.as_str()))
            },
            // Why: a new message (the person's, or a reply's first part)
            // rises 4 pt as it fades in, once (section 4.1); only the last
            // row can be new, and what streams into it afterwards does not
            // move. A record, a held call or a meta line is not a message
            // and lands at once, so a row that follows it never cuts its
            // fade short.
            move |s: &S, i| {
                let state = read(s);
                let row = entry::row(t, state, i, size, (send, write));
                if i + 1 == state.rows.len() && is_message(state, i) {
                    systemprompt_ui_components::motion::entrance(t, row)
                } else {
                    row
                }
            },
        )
        .virtual_rows_version(
            state.rows.version
                ^ state.artifacts.fingerprint()
                ^ crate::inline_artifact::edits_version(&state.artifact_edits),
        )
        // Why: Tab walks the transcript's rows in order, and a row Tab
        // scrolls to keeps the rows after it mounted, so the next Tab still
        // reaches them on a short Compact viewport (Rune's default keeps two
        // viewports, which a tall row can outgrow).
        .virtual_overscan(TAB_OVERSCAN, TAB_EDGE);
    let viewport = col()
        .key(TRANSCRIPT_KEY)
        .role("log")
        .label(W::Transcript.text(l))
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .scroll(ScrollSpec::stick_bottom())
        .scroll_edge_fade(s.lg)
        .scroll_margin(s.lg)
        .on_at_bottom(move |s: &mut S, at| write(s).set_following(at))
        .child(rows)
        .children(state.awaits_reply().then(|| pending(t, l, size)));
    // Why: the way back down takes a band of its own between the list and
    // the composer, so it never covers a line of the conversation.
    let mut stack = col()
        .key("transcript-stack")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .child(viewport);
    if !state.following && (state.unseen > 0 || state.rows.is_streaming()) {
        stack = stack.child(new_below(t, (l, state.unseen), size, send));
    }
    stack
}

fn is_message(state: &TranscriptState, i: usize) -> bool {
    state
        .rows
        .rows
        .get(i)
        .is_some_and(|row| matches!(row.kind, RowKind::User { .. } | RowKind::Assistant { .. }))
}

// Why: the pending reply sits in the reading column after the last row,
// with a row's own spacing, so the first part takes its place in line.
fn pending(t: &Tokens, l: Locale, size: SizeClass) -> El {
    let s = &t.layout.space;
    systemprompt_ui_components::motion::entrance(
        t,
        col()
            .key("reply-pending-row")
            .w_full()
            .pt(s.sm)
            .pb(s.md)
            .child(message::pending(t, l, size)),
    )
}

fn new_below<S: 'static>(
    t: &Tokens,
    (l, unseen): (Locale, usize),
    size: SizeClass,
    send: super::Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let words = strings::unseen(l, unseen);
    let pill = row()
        .key("new-below")
        .role("button")
        .label(W::JumpToEnd.text(l))
        .description(words.clone())
        .focusable(true)
        .min_h(look::hit(t, size))
        .px(s.md)
        .center_y()
        .radius(t.layout.control_radius)
        .fill(look::quiet_fill(t))
        .live_region(LiveRegion::Polite)
        .on_press_tx(move |state: &mut S, tx| {
            send(state, TranscriptIntent::JumpToEnd);
            tx.scroll_to_bottom(TRANSCRIPT_KEY);
        })
        .child(
            text(words)
                .font(TextRole::Meta.style(t, size))
                .color(k.c.text_base)
                .a11y_hidden(),
        );
    row()
        .key("new-below-slot")
        .w_full()
        .pt(s.xs)
        .justify_center()
        .child(pill)
}
