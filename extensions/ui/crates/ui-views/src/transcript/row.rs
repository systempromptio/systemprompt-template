//! One row of the list by index: the reading column around the part the row
//! is, with the row's own vertical padding (a virtual list measures rows, so
//! they space themselves rather than the list).

use systemprompt_ui_components::motion;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::rows::RowKind;
use super::{Dispatch, TranscriptState, approval, column, message, meta, tool};
use systemprompt_ui_components::size_class::SizeClass;

// Why: what a row that opens in place needs besides its own part.
pub struct Ctx<'a, S> {
    pub t: &'a Tokens,
    pub key: &'a str,
    pub open: bool,
    pub size: SizeClass,
    pub send: Dispatch<S>,
}

pub fn row<S: 'static>(
    t: &Tokens,
    state: &TranscriptState,
    i: usize,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let Some(entry) = state.rows.rows.get(i) else {
        return col().key(format!("gone-{i}"));
    };
    let s = &t.layout.space;
    let key = entry.key.as_str();
    let ctx = Ctx {
        t,
        key,
        open: state.is_expanded(key),
        size,
        send,
    };
    let (body, pad) = match &entry.kind {
        RowKind::Earlier { more } => (meta::earlier(t, *more, size, send), s.sm),
        RowKind::Day { label } => (meta::day(t, label), s.xs),
        RowKind::User { text, files, ago } => (message::user(t, text, files, ago), s.md),
        RowKind::Assistant { text, streaming } => {
            (message::assistant::<S>(t, key, text, *streaming), s.sm)
        },
        RowKind::Reasoning { text, streaming } => {
            (message::reasoning(&ctx, text, *streaming), s.xxs)
        },
        RowKind::Tool(call) => (tool::tool(&ctx, call), s.xxs),
        RowKind::Approval { call } => match state.approval(call) {
            Some(pending) => (approval::approval_card(t, pending, size, send), s.sm),
            None => (col(), s.none),
        },
        RowKind::Compacted => (meta::compacted(t), s.sm),
        RowKind::Error { message, error } => (meta::error(t, message, error, size, send), s.sm),
        RowKind::Usage { total, .. } => (meta::usage(t, *total), s.xxs),
    };
    let el = column::reading_column(t, size, key.to_owned(), body).py(pad);
    motion::reflow(t, el)
}
