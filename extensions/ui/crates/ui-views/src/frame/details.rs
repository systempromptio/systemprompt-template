//! What the details panel shows for the open session: its project, model
//! and mode, the tokens and cost the store holds for it, the todo list it
//! last wrote, the governance line and where its record on the instance
//! stands. A definition list in a section card: the names in an aligned
//! column in secondary text, the values in primary text, a hairline between
//! rows. Todos and Changes follow under section titles, each in its own
//! card. Each fact the host does not have is left out; an empty todo list is
//! one muted line inside its card.

use crate::frame::strings::FrameWords;
use systemprompt_models::session::transcript::{TodoLine, TodoProgress};
use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::divided;
use systemprompt_ui_components::size_class::DetailsAt;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, ScrollSpec, col, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::{SizeClass, row_height, strings};

// Why: the name column's width, so every value starts on one edge.
const NAME_COLUMN: f32 = 96.0;

pub const DETAILS_SHEET: &str = "details-sheet";

// Why: in a narrow window the working pane (the session's details and what
// else it holds) rises as a bottom sheet over the conversation instead of a
// column beside it: the theme's share of the height (`layout.sheet-share`),
// the surface corner on its top two corners, a strip of the chat left in
// view above it. Wider, the pane is returned as it came.
pub(super) fn sheet(t: &Tokens, size: SizeClass, pane: El) -> El {
    if size.details_at() != DetailsAt::Sheet {
        return pane;
    }
    let s = &t.layout.space;
    let k = &t.kit;
    let panel = col()
        .key(DETAILS_SHEET)
        .w_full()
        .h_frac(t.layout.sheet_share)
        .pin(Some(s.none), None, Some(s.none), Some(s.none))
        .corners(SizeClass::sheet_corners(t))
        .clip_soft(s.none)
        .child(pane);
    k.elevate(panel, &k.elevation.overlay)
}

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
    pub locale: Locale,
}

fn fact(
    t: &Tokens,
    (key, name): (&str, &str),
    value: String,
    size: SizeClass,
    locale: Locale,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    row()
        .key(format!("fact-{key}"))
        .label(strings::fact_line(locale, name, &value))
        .w_full()
        .min_h(row_height(t, size))
        .py(s.xs)
        .gap(s.md)
        .center_y()
        .child(
            text(name.to_owned())
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_muted)
                .w(NAME_COLUMN)
                .truncate()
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

fn progress(status: TodoProgress, locale: Locale) -> &'static str {
    match status {
        TodoProgress::Pending => FrameWords::TodoPending,
        TodoProgress::InProgress => FrameWords::TodoInProgress,
        TodoProgress::Completed => FrameWords::TodoDone,
        TodoProgress::Cancelled => FrameWords::TodoCancelled,
    }
    .text(locale)
}

fn todo(t: &Tokens, index: usize, line: &TodoLine, size: SizeClass, locale: Locale) -> El {
    let k = &t.kit;
    let (role, ink) = match line.status {
        TodoProgress::InProgress => (TextRole::BodyStrong, k.c.text_base),
        TodoProgress::Pending => (TextRole::Body, k.c.text_base),
        TodoProgress::Completed | TodoProgress::Cancelled => (TextRole::Body, k.c.text_muted),
    };
    row()
        .key(format!("todo-{index}"))
        .role("listitem")
        .label(strings::pair(
            locale,
            &line.content,
            progress(line.status, locale),
        ))
        .w_full()
        .min_h(row_height(t, size))
        .py(t.layout.space.xs)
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

fn todos(t: &Tokens, lines: &[TodoLine], size: SizeClass, locale: Locale) -> El {
    let list = col()
        .key("todos")
        .role("list")
        .label(FrameWords::FactTodos.text(locale))
        .w_full();
    if lines.is_empty() {
        let none = empty_line(t, "no-todos", FrameWords::NoTodos.text(locale), size);
        return section(t, "todos", list.child(none));
    }
    let rows = lines
        .iter()
        .enumerate()
        .map(|(i, line)| todo(t, i, line, size, locale))
        .collect();
    section(t, "todos", list.children(divided(t, "todos", rows)))
}

// Why: a section's empty line keeps a row's height, so an empty card is as
// tall as one row and reads as "nothing here", not as a missing card.
pub(super) fn empty_line(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .font(TextRole::Body.style(t, size))
        .color(t.kit.c.text_muted)
        .min_h(row_height(t, size))
        .py(t.layout.space.xs)
        .truncate()
}

// Why: the card that holds one section's list on the raised surface.
pub(super) fn section(t: &Tokens, key: &str, list: El) -> El {
    Card::new(format!("{key}-card")).child(list).build(t)
}

pub(super) fn heading(t: &Tokens, key: &str, words: &str, size: SizeClass) -> El {
    text(words.to_owned())
        .key(key.to_owned())
        .role("heading")
        .level(3)
        .font(TextRole::SectionTitle.style(t, size))
        .color(t.kit.c.text_base)
        .pt(t.layout.space.sm)
}

#[must_use]
pub fn details_panel(t: &Tokens, facts: &DetailFacts, size: SizeClass) -> El {
    let s = &t.layout.space;
    let locale = facts.locale;
    let mut rows = Vec::new();
    let named = [
        (
            "project",
            FrameWords::FactProject.text(locale),
            facts.project.clone(),
        ),
        (
            "model",
            FrameWords::FactModel.text(locale),
            facts.model.clone(),
        ),
        (
            "mode",
            FrameWords::FactMode.text(locale),
            facts.mode.clone(),
        ),
        (
            "tokens",
            FrameWords::FactTokens.text(locale),
            facts.tokens.map(strings::tokens),
        ),
        (
            "cost",
            FrameWords::FactCost.text(locale),
            facts.cost_microdollars.map(strings::cost),
        ),
    ];
    for (key, name, value) in named {
        if let Some(value) = value {
            rows.push(fact(t, (key, name), value, size, locale));
        }
    }
    rows.push(fact(
        t,
        ("governance", FrameWords::FactGovernance.text(locale)),
        strings::sync(locale, facts.governance),
        size,
        locale,
    ));
    if let Some(record) = facts.record.clone() {
        rows.push(fact(
            t,
            ("record", FrameWords::FactRecord.text(locale)),
            record,
            size,
            locale,
        ));
    }
    let facts_list = col()
        .key("facts")
        .role("list")
        .label(FrameWords::Details.text(locale))
        .w_full()
        .children(divided(t, "facts", rows));
    col()
        .key("details")
        .w_full()
        .grow(1.0)
        .min_h(s.none)
        .padding(s.md)
        .gap(s.sm)
        .scroll(ScrollSpec::default())
        .child(section(t, "facts", facts_list))
        .child(heading(
            t,
            "todos-title",
            FrameWords::FactTodos.text(locale),
            size,
        ))
        .child(todos(t, &facts.todos, size, locale))
}
