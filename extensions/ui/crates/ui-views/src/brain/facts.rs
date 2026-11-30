//! The facts: a search field, the filters as toggles, and the list, each
//! fact a two-line row with what it says over its kind, subject, source
//! and time. Opening one flies its statement to the detail's heading.

use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, Transition, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::{TextInput, glyphs};

use super::detail::{FACT_HEADING_KEY, fact_match};
use super::model::{FactRow, FilterChip};
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::{ago_words, touch_target};
use crate::look;

pub const FACTS_KEY: &str = "brain-facts";
pub const FACT_SEARCH_KEY: &str = "brain-search";

#[must_use]
pub fn fact_key(id: &str) -> String {
    format!("fact-{id}")
}

// Why: a fact reads as two lines (what it says over where it is from), and
// never under a touch target.
pub(super) fn two_line(t: &Tokens, size: SizeClass) -> f32 {
    let k = &t.kit;
    let lines = k.ty.ui.line_height + k.ty.small.line_height + t.layout.space.xs * 2.0;
    lines.max(touch_target(t, size))
}

pub(super) fn frame(t: &Tokens, key: String, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .min_h(two_line(t, size))
        .px(s.sm)
        .py(s.xs)
        .gap(s.sm)
        .center_y()
        .radius(t.kit.radius.md)
}

pub(super) fn search<S: 'static>(
    t: &Tokens,
    edit: &TextEdit,
    filters: &[FilterChip],
    host: BrainHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let field = TextInput::new(edit)
        .label(strings::SEARCH)
        .placeholder(strings::SEARCH_HINT)
        .width(None)
        .on_edit(host.search)
        .on_submit(move |state: &mut S, _| send(state, BrainIntent::Search))
        .build(&t.kit)
        .key(FACT_SEARCH_KEY)
        .w_full()
        .min_h(touch_target(t, size));
    let chips = row()
        .key("brain-filters")
        .role("group")
        .label(strings::FILTERS)
        .w_full()
        .gap(s.xs)
        .flex_wrap()
        .children(filters.iter().map(|chip| filter(t, chip, size, send)));
    col()
        .key("brain-find")
        .role("search")
        .label(strings::SEARCH)
        .w_full()
        .gap(s.xs)
        .child(field)
        .child(chips)
}

fn filter<S: 'static>(t: &Tokens, chip: &FilterChip, size: SizeClass, send: Dispatch<S>) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let id = chip.id.clone();
    let mut el = row()
        .key(format!("filter-{}", chip.id.as_str()))
        .role("checkbox")
        .label(chip.label.clone())
        .checked(chip.on)
        .min_h(touch_target(t, size))
        .px(s.sm)
        .gap(s.xxs)
        .center_y()
        .radius(t.layout.radius_full)
        .border(t.layout.hairline, k.c.border_base)
        .motion(t.motion.control);
    if chip.on {
        el = el.fill(t.colors.interaction_selected).child(
            icon(&glyphs::CHECK_SMALL, t.icons.sm)
                .color(k.c.icon_base)
                .a11y_hidden(),
        );
    }
    el = el.child(
        text(chip.label.clone())
            .font(k.ty.small_medium)
            .color(k.c.text_base)
            .a11y_hidden(),
    );
    k.interactive(el.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press(move |state: &mut S| send(state, BrainIntent::ToggleFilter(id.clone())))
}

pub(super) fn list<S: 'static>(
    t: &Tokens,
    facts: &[FactRow],
    selected: Option<&crate::transcript::RowRef>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    col()
        .key(FACTS_KEY)
        .role("list")
        .label(strings::FACTS)
        .w_full()
        .focus_group()
        .children(
            facts
                .iter()
                .map(|fact| one(t, fact, selected == Some(&fact.id), size, send)),
        )
}

fn one<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    selected: bool,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let ago = ago_words(fact.when.ago_ms);
    // Why: a fact is its words, so they wrap to a second line before they
    // are cut.
    let mut statement = text(fact.statement.clone())
        .font(k.ty.ui)
        .color(k.c.text_base)
        .wrap()
        .max_lines(2)
        .a11y_hidden();
    // Why: the statement carries the shared id only while its fact is not
    // open, so opening one is a single flight to the detail's heading.
    statement = if selected {
        statement
            .key("statement-open")
            .transition(Transition::opacity())
            .transition_motion(t.motion.reflow, t.motion.reflow)
    } else {
        statement
            .key("statement")
            .matched(fact_match(fact.id.as_str()))
            .matched_motion(t.motion.morph)
    };
    let meta = format!(
        "{}, {}",
        strings::fact_line(&fact.kind, &fact.subject),
        strings::from(&fact.source, &ago)
    );
    let copy = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(statement)
        .child(
            text(meta)
                .font(look::tabular(k.ty.small))
                .color(k.c.text_muted)
                .wrap()
                .max_lines(2)
                .a11y_hidden(),
        );
    let mut root = frame(t, fact_key(fact.id.as_str()), size)
        .role("listitem")
        .label(fact.statement.clone())
        .description(format!(
            "{}{}, {}, {}",
            if fact.pinned { strings::PINNED } else { "" },
            fact.status,
            strings::fact_line(&fact.kind, &fact.subject),
            strings::from(&fact.source, &fact.when.absolute)
        ))
        .focus_selected(selected)
        .motion(t.motion.control)
        .child(copy);
    if selected {
        root = root.fill(t.colors.interaction_selected);
    }
    if fact.pinned {
        root = root.child(
            icon(&glyphs::STAR_FILLED, t.icons.sm)
                .color(k.c.icon_muted)
                .a11y_hidden(),
        );
    }
    let id = fact.id.clone();
    k.interactive(root.focusable(true))
        .focus_ring(s.xxs, s.none, k.c.border_focus)
        .on_press_tx(move |state: &mut S, tx| {
            send(state, BrainIntent::OpenFact(id.clone()));
            let ring = tx.focus_visible();
            tx.focus_when_shown(FACT_HEADING_KEY, ring);
        })
}
