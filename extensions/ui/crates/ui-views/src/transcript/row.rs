//! One row of the list by index: the row's part across the reading column
//! the frame owns, with the row's own vertical padding (a virtual list
//! measures rows, so they space themselves rather than the list). A run of
//! consecutive tool calls joins into one group, so its rows take no padding
//! between them.

use std::cell::Cell;

use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::rows::RowKind;
use super::tool::Run;
use super::{
    Dispatch, TranscriptState, actions, approval_record, clock, held, message, meta, strings, tool,
};
use crate::frame::LayoutPrefs;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;

/// How the reader asked the conversation to read (Settings, Conversation):
/// long messages of theirs folded, code wrapped, the replying agent named.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub collapse_long: bool,
    pub wrap_code: bool,
    pub show_agent: bool,
}

impl Default for Reading {
    fn default() -> Self {
        Self {
            collapse_long: true,
            wrap_code: true,
            show_agent: true,
        }
    }
}

impl From<&LayoutPrefs> for Reading {
    fn from(prefs: &LayoutPrefs) -> Self {
        Self {
            collapse_long: prefs.collapse_long_messages,
            wrap_code: prefs.wrap_code,
            show_agent: prefs.show_agent,
        }
    }
}

thread_local! {
    static READING: Cell<Reading> = const { Cell::new(Reading {
        collapse_long: true,
        wrap_code: true,
        show_agent: true,
    }) };
}

// Why: the host sets the reader's choice before it builds the view, as it
// sets the environment, so the rows read it without a signature changing.
pub fn set_reading(reading: Reading) {
    READING.with(|r| r.set(reading));
}

#[must_use]
pub fn reading() -> Reading {
    READING.with(Cell::get)
}

// Why: what a row that opens in place needs besides its own part.
pub(crate) struct Ctx<'a, S> {
    pub t: &'a Tokens,
    pub locale: Locale,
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
    (i, message, user, streaming): (usize, &str, bool, bool),
    body: El,
    send: Dispatch<S>,
) -> El {
    let later = state
        .rows
        .rows
        .iter()
        .skip(i + 1)
        .any(|r| matches!(&r.kind, RowKind::Assistant { message: m, .. } if m == message));
    if !state.message_actions || streaming || later {
        return body;
    }
    let copied = state.copied.as_deref() == Some(message);
    let revertible = user && !state.busy;
    body.child(actions::message_actions(
        t,
        (state.locale, message),
        (copied, revertible),
        send,
    ))
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(crate) fn row<S: 'static>(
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
    let read = reading();
    let lang = state.locale;
    let ctx = Ctx {
        t,
        locale: lang,
        key,
        open: state.is_expanded(key),
        size,
        send,
    };
    let (body, top, bottom) = match &entry.kind {
        RowKind::Earlier { more } => (meta::earlier(t, (lang, *more), size, send), s.sm, s.sm),
        RowKind::Day { days_ago } => {
            let label = strings::day(lang, *days_ago);
            (meta::day(t, &label), s.xs, s.xs)
        },
        RowKind::User {
            text,
            files,
            ago_ms,
            at_ms,
        } => {
            let fold = message::Fold::of(state, key, text, read.collapse_long);
            let (ago, at) = (strings::ago(lang, *ago_ms), clock::absolute(lang, *at_ms));
            let user = message::user(&ctx, text, files, (&ago, &at), &fold);
            let blank = text.trim().is_empty();
            (
                with_actions(t, state, (i, key, true, blank), user, send),
                s.md,
                s.md,
            )
        },
        RowKind::Assistant {
            message: id,
            text,
            streaming,
            agent,
        } => {
            let reply = message::assistant::<S>(
                t,
                (lang, size),
                message::AssistantReply {
                    key,
                    message: id,
                    source: text,
                    streaming: *streaming,
                    agent: agent.as_deref().filter(|_| read.show_agent),
                },
            );
            (
                with_actions(t, state, (i, id, false, *streaming), reply, send),
                s.sm,
                s.sm,
            )
        },
        RowKind::Reasoning {
            text,
            streaming,
            elapsed_ms,
        } => (
            message::reasoning(&ctx, text, (*streaming, *elapsed_ms)),
            s.xxs,
            s.xxs,
        ),
        RowKind::Tool(call) => {
            let run = Run {
                first: !is_tool(state, i.checked_sub(1)),
                last: !is_tool(state, Some(i + 1)),
            };
            let top = if run.first { s.xs } else { s.none };
            let bottom = if run.last { s.xs } else { s.none };
            let rule = state.denial_rules.get(&call.call).map(String::as_str);
            let drawn = tool::tool(&ctx, call, run, rule);
            let drawn = if state.is_held(&call.call) {
                col()
                    .key("tool-held")
                    .w_full()
                    .gap(s.xxs)
                    .child(drawn)
                    .child(held::waiting(t, (state.locale, &call.call), size, send))
            } else {
                drawn
            };
            (drawn, top, bottom)
        },
        // Why: a denial is already said on the tool's own row, with what to
        // do next; a record line would repeat it unless it carries the
        // person's reason.
        RowKind::Approval { call } => match state.record(call) {
            Some(r) if r.has_line() => (
                approval_record::record(t, state.locale, r, size),
                s.sm,
                s.sm,
            ),
            _ => (col(), s.none, s.none),
        },
        RowKind::Held { call } => (
            held::waiting(t, (state.locale, call), size, send),
            s.xs,
            s.xs,
        ),
        RowKind::Compacted => (meta::compacted(t, lang, size), s.sm, s.sm),
        RowKind::Error { message, error } => {
            let at = (lang, key, ctx.open);
            (meta::error(t, at, (message, error), size, send), s.sm, s.sm)
        },
        RowKind::Usage { figures, .. } => meta::usage(t, lang, figures, size)
            .map_or_else(|| (col(), s.none, s.none), |line| (line, s.none, s.xxs)),
    };
    col()
        .key(key.to_owned())
        .w_full()
        .pt(top)
        .pb(bottom)
        .child(body)
}
