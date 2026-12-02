//! The facts: a search field, the filters as the kit's pressable chips, and
//! the list, each fact the kit list row's two-line
//! anatomy: what it says over its kind, source and time in the
//! meta role. Opening one shows it in the detail.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::detail::FACT_HEADING_KEY;
use super::model::{FactRow, FilterChip};
use super::strings::BrainWords as W;
use super::{BrainHost, BrainIntent, Dispatch, strings};
use crate::drive::{ago_words, touch_target};
use crate::look;

pub const FACTS_KEY: &str = "brain-facts";
pub(crate) const FACT_SEARCH_KEY: &str = "brain-search";

#[must_use]
pub fn fact_key(id: &str) -> String {
    format!("fact-{id}")
}

// Why: a fact reads as two lines (what it says over where it is from): the
// kit list row's tall height, never under a touch target.
pub(super) const fn two_line(t: &Tokens, size: SizeClass) -> f32 {
    t.layout.row_tall.max(touch_target(t, size))
}

pub(super) fn frame(t: &Tokens, key: String, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key)
        .w_full()
        .min_h(two_line(t, size))
        .px(s.md)
        .py(s.xs)
        .gap(s.md)
        .center_y()
        .radius(t.kit.radius.md)
}

pub(super) fn search<S: 'static>(
    t: &Tokens,
    edit: &TextEdit,
    filters: &[FilterChip],
    host: BrainHost<S>,
    (size, locale): (SizeClass, Locale),
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let field = TextFieldProps::new(FACT_SEARCH_KEY, W::Search.text(locale))
        .labelless()
        .placeholder(W::SearchHint.text(locale))
        .view_with(t, edit, host.search, |input| {
            input.on_submit(move |state: &mut S, _| send(state, BrainIntent::Search))
        })
        .min_h(touch_target(t, size));
    let chips = row()
        .key("brain-filters")
        .role("group")
        .label(W::Filters.text(locale))
        .w_full()
        .gap(s.xs)
        .flex_wrap()
        .children(filters.iter().map(|chip| filter(t, chip, size, send)));
    col()
        .key("brain-find")
        .role("search")
        .label(W::Search.text(locale))
        .w_full()
        .gap(s.xs)
        .child(field)
        .child(chips)
}

// Why: a filter is the kit's pressable chip: quiet until chosen, then in
// its subtle fill.
fn filter<S: 'static>(t: &Tokens, chip: &FilterChip, size: SizeClass, send: Dispatch<S>) -> El {
    let id = chip.id.clone();
    Chip::new(format!("filter-{}", chip.id.as_str()), chip.label.clone())
        .size(ChipSize::Md)
        .selected(chip.on)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, BrainIntent::ToggleFilter(id.clone())))
        .build(t)
        // Why: the kit chip's phone target is the theme's minimum, which a
        // dense brand sets under a finger's 44 pt; the row's target holds.
        .min_h(touch_target(t, size))
}

pub(super) fn list<S: 'static>(
    t: &Tokens,
    facts: &[FactRow],
    selected: Option<&crate::transcript::RowRef>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    col()
        .key(FACTS_KEY)
        .role("list")
        .label(W::Facts.text(locale))
        .w_full()
        .focus_group()
        .children(
            facts
                .iter()
                .map(|fact| one(t, fact, selected == Some(&fact.id), (size, locale), send)),
        )
}

fn one<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    selected: bool,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let ago = ago_words(locale, fact.when.ago_ms);
    // Why: a fact is its words, so they wrap to a second line before they
    // are cut.
    let statement = text(fact.statement.clone())
        .font(TextRole::Body.style(t, size))
        .color(k.c.text_base)
        .wrap()
        .max_lines(2)
        .a11y_hidden()
        .key("statement");
    let meta = strings::fact_meta(locale, &fact.kind, &fact.source, &ago);
    let copy = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(statement)
        .child(
            text(meta)
                .font(look::tabular(TextRole::Meta.style(t, size)))
                .color(TextRole::Meta.ink(t))
                .wrap()
                .max_lines(2)
                .a11y_hidden(),
        );
    let mut root = frame(t, fact_key(fact.id.as_str()), size)
        .role("listitem")
        .label(fact.statement.clone())
        .description(strings::description(
            locale,
            fact.pinned,
            &fact.status,
            &strings::fact_meta(locale, &fact.kind, &fact.source, &fact.when.absolute),
        ))
        .focus_selected(selected)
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
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        )
        .on_press_tx(move |state: &mut S, tx| {
            send(state, BrainIntent::OpenFact(id.clone()));
            let ring = tx.focus_visible();
            tx.focus_when_shown(FACT_HEADING_KEY, ring);
        })
}
