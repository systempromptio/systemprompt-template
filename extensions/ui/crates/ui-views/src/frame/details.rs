//! What the details panel shows for the open session: its project, model
//! and mode, the tokens and cost the store holds for it, the todo list it
//! last wrote, the governance line and where its record on the instance
//! stands. Each fact the host does not have is
//! left out; an empty todo list is one muted line.

use systemprompt_screens::governance::SyncLine;
use systemprompt_screens::transcript::{TodoLine, TodoProgress};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{SizeClass, row_height, strings};

/// The open session's facts, as plain data the host reads from its store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailFacts {
    pub project: Option<String>,
    pub model: Option<String>,
    pub mode: Option<String>,
    pub tokens: Option<u64>,
    pub cost_microdollars: Option<i64>,
    pub todos: Vec<TodoLine>,
    pub governance: SyncLine,
    // Why: the session's record on the instance; absent when the instance
    // admits no sessions from this device.
    pub record: Option<String>,
}

const FACT_RECORD: &str = "Record";

fn fact(t: &Tokens, key: &str, name: &str, value: String, size: SizeClass) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key(format!("fact-{key}"))
        .label(format!("{name}: {value}"))
        .w_full()
        .min_h(row_height(t, size))
        .gap(s.sm)
        .center_y()
        .child(
            text(name.to_owned())
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_muted)
                .a11y_hidden(),
        )
        .child(
            text(value)
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        )
}

const fn progress(status: TodoProgress) -> &'static str {
    match status {
        TodoProgress::Pending => "to do",
        TodoProgress::InProgress => "in progress",
        TodoProgress::Completed => "done",
        TodoProgress::Cancelled => "cancelled",
    }
}

fn todo(t: &Tokens, index: usize, line: &TodoLine, size: SizeClass) -> El {
    let k = &t.kit;
    let (role, ink) = match line.status {
        TodoProgress::InProgress => (TextRole::BodyStrong, k.c.text_base),
        TodoProgress::Pending => (TextRole::Body, k.c.text_base),
        TodoProgress::Completed | TodoProgress::Cancelled => (TextRole::Body, k.c.text_muted),
    };
    row()
        .key(format!("todo-{index}"))
        .role("listitem")
        .label(format!("{}, {}", line.content, progress(line.status)))
        .w_full()
        .min_h(row_height(t, size))
        .center_y()
        .child(
            text(line.content.clone())
                .font(role.style(t, size))
                .color(ink)
                .grow(1.0)
                .truncate()
                .a11y_hidden(),
        )
}

fn todos(t: &Tokens, lines: &[TodoLine], size: SizeClass) -> El {
    let k = &t.kit;
    let list = col()
        .key("todos")
        .role("list")
        .label(strings::FACT_TODOS)
        .w_full();
    if lines.is_empty() {
        return list.child(
            text(strings::NO_TODOS)
                .key("no-todos")
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_muted)
                .truncate(),
        );
    }
    list.children(
        lines
            .iter()
            .enumerate()
            .map(|(i, line)| todo(t, i, line, size)),
    )
}

pub(super) fn heading(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .role("heading")
        .level(3)
        .font(TextRole::Meta.style(t, size))
        .color(t.kit.c.text_muted)
        .pt(t.layout.space.sm)
}

#[must_use]
pub fn details_panel(t: &Tokens, facts: &DetailFacts, size: SizeClass) -> El {
    let s = &t.layout.space;
    let mut facts_list = col()
        .key("facts")
        .role("list")
        .label(strings::DETAILS)
        .w_full();
    let named = [
        ("project", strings::FACT_PROJECT, facts.project.clone()),
        ("model", strings::FACT_MODEL, facts.model.clone()),
        ("mode", strings::FACT_MODE, facts.mode.clone()),
        (
            "tokens",
            strings::FACT_TOKENS,
            facts.tokens.map(strings::tokens),
        ),
        (
            "cost",
            strings::FACT_COST,
            facts.cost_microdollars.map(strings::cost),
        ),
    ];
    for (key, name, value) in named {
        if let Some(value) = value {
            facts_list = facts_list.child(fact(t, key, name, value, size));
        }
    }
    facts_list = facts_list.child(fact(
        t,
        "governance",
        strings::FACT_GOVERNANCE,
        strings::sync(facts.governance),
        size,
    ));
    if let Some(record) = facts.record.clone() {
        facts_list = facts_list.child(fact(t, "record", FACT_RECORD, record, size));
    }
    col()
        .key("details")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .px(s.md)
        .pb(s.md)
        .scroll(ScrollSpec::default())
        .child(facts_list)
        .child(heading(t, "todos-title", strings::FACT_TODOS, size))
        .child(todos(t, &facts.todos, size))
}
