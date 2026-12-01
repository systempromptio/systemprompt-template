//! One row of the list by index: the row's part across the reading column
//! the frame owns, with the row's own vertical padding (a virtual list
//! measures rows, so they space themselves rather than the list). A run of
//! consecutive tool calls joins into one group, so its rows take no padding
//! between them.

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::rows::RowKind;
use super::tool::Run;
use super::{Dispatch, TranscriptState, actions, approval, message, meta, tool};
use systemprompt_ui_components::size_class::SizeClass;

// Why: what a row that opens in place needs besides its own part.
pub struct Ctx<'a, S> {
    pub t: &'a Tokens,
    pub key: &'a str,
    pub open: bool,
    pub size: SizeClass,
    pub send: Dispatch<S>,
}

fn is_tool(state: &TranscriptState, i: Option<usize>) -> bool {
    i.and_then(|i| state.rows.rows.get(i))
        .is_some_and(|row| matches!(row.kind, RowKind::Tool(_)))
}

// Why: a message's actions sit inside its hover group, so they show with
// the message, once under it: a reply's under its last text. A streaming
// reply has nothing settled to act on yet. A user message can be reverted
// to while no run is going, which the engine refuses otherwise.
fn with_actions<S: 'static>(
    t: &Tokens,
    state: &TranscriptState,
    (i, message, user): (usize, &str, bool),
    streaming: bool,
    body: El,
    send: Dispatch<S>,
) -> El {
    let later = state.rows.rows.iter().skip(i + 1).any(|r| {
        matches!(&r.kind, RowKind::Assistant { message: m, .. } if m == message)
    });
    if !state.message_actions || streaming || later {
        return body;
    }
    let copied = state.copied.as_deref() == Some(message);
    let revertible = user && !state.busy;
    body.child(actions::message_actions(t, message, (copied, revertible), send))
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
    let (body, top, bottom) = match &entry.kind {
        RowKind::Earlier { more } => (meta::earlier(t, *more, size, send), s.sm, s.sm),
        RowKind::Day { label } => (meta::day(t, label), s.xs, s.xs),
        RowKind::User {
            text,
            files,
            ago,
            at,
        } => {
            let user = message::user(t, text, files, (ago, at), size);
            let blank = text.trim().is_empty();
            (with_actions(t, state, (i, key, true), blank, user, send), s.md, s.md)
        },
        RowKind::Assistant {
            message: id,
            text,
            streaming,
        } => {
            let reply = message::assistant::<S>(
                t,
                size,
                message::AssistantReply {
                    key,
                    message: id,
                    source: text,
                    streaming: *streaming,
                },
            );
            (with_actions(t, state, (i, id, false), *streaming, reply, send), s.sm, s.sm)
        },
        RowKind::Reasoning { text, streaming } => {
            (message::reasoning(&ctx, text, *streaming), s.xxs, s.xxs)
        },
        RowKind::Tool(call) => {
            let run = Run {
                first: !is_tool(state, i.checked_sub(1)),
                last: !is_tool(state, Some(i + 1)),
            };
            let top = if run.first { s.xs } else { s.none };
            let bottom = if run.last { s.xs } else { s.none };
            let rule = state.denial_rules.get(&call.call).map(String::as_str);
            (tool::tool(&ctx, call, run, rule), top, bottom)
        },
        RowKind::Approval { call } => match state.approval(call) {
            Some(pending) => (approval::approval_card(t, pending, size, send), s.sm, s.sm),
            None => (col(), s.none, s.none),
        },
        RowKind::Compacted => (meta::compacted(t, size), s.sm, s.sm),
        RowKind::Error { message, error } => {
            (meta::error(t, message, error, size, send), s.sm, s.sm)
        },
        RowKind::Usage {
            message: id, total, ..
        } => match meta::usage(t, id, *total, size) {
            Some(line) => (line, s.none, s.xxs),
            None => (col(), s.none, s.none),
        },
    };
    col()
        .key(key.to_owned())
        .w_full()
        .pt(top)
        .pb(bottom)
        .child(body)
}
