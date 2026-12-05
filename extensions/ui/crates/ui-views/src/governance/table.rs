//! The decisions table of the Governance centre: a header row of column
//! names in the small medium step over a one point rule, then one row per
//! decision, ruled off from the next, taking the hover overlay under the
//! pointer, the selection ground while its decision is open in the working
//! pane, and opening it there when pressed.
//!
//! The outcome and the age keep their own widths so the pill and the age
//! never clip; the call takes the room that is left. Where the page is
//! wide and no decision is open in the working pane the rule has a column of
//! its own; elsewhere it is the call's quieter second line, so nothing
//! squeezes to a few letters at the smallest window or beside the pane. With
//! no decisions at all the table is the kit's empty state, with no header.

use systemprompt_ui_components::layout::edge;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::{glyphs, typography};

use super::model::DecisionFilter;
use super::rows::action_chip;
use super::states::{muted_line, two_line_height};
use super::strings::{self, GovernanceWords as W};
use super::{Dispatch, GovernanceDetail, GovernanceIntent, GovernorDecision};

pub const DECISIONS_TABLE_KEY: &str = "governance-table";

// Why: the outcome column holds the longest outcome pill of the four
// languages at the desktop size with room to spare, and the age column the
// longest age, so neither clips nor pushes into the call.
const OUTCOME_COLUMN: f32 = 120.0;
const WHEN_COLUMN: f32 = 112.0;
// Why: where the rule has a column it shares the flexible room with the
// call two to one; the call is what a reader scans for.
const CALL_SHARE: f32 = 3.0;
const RULE_SHARE: f32 = 2.0;

pub(super) type Cx = (SizeClass, Locale);

fn fixed(el: El, width: f32) -> El {
    el.w(width).min_w(width)
}

fn flexible(el: El, share: f32, t: &Tokens) -> El {
    el.grow(share).shrink().min_w(t.layout.space.none)
}

// Why: the header labels the columns rather than reading as a row of
// data: the small medium step in the muted ink, at the row's height, over
// the one point rule in the base border, in the same cells the rows use so
// every name stands over its column.
fn head(t: &Tokens, (size, l): Cx, wide: bool) -> El {
    let s = &t.layout.space;
    let c = &t.kit.c;
    let name = |key: &str, words: W| {
        let words = strings::word(l, words);
        text(words.to_owned())
            .key(format!("governance-col-{key}"))
            .role("columnheader")
            .label(words.to_owned())
            .font(typography::TextRole::Meta.style(t, size))
            .color(c.text_muted)
            .truncate()
    };
    row()
        .key("governance-table-head")
        .role("row")
        .w_full()
        .min_h(size.row_height(t))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .border_sides([s.none, s.none, edge(t), s.none], c.border_base)
        .child(fixed(name("outcome", W::ColOutcome), OUTCOME_COLUMN))
        .child(flexible(name("call", W::ColCall), CALL_SHARE, t))
        .children(wide.then(|| flexible(name("rule", W::ColRule), RULE_SHARE, t)))
        .child(fixed(name("when", W::ColWhen), WHEN_COLUMN))
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn line<S: 'static>(
    t: &Tokens,
    decision: &GovernorDecision,
    ((size, l), wide): (Cx, bool),
    selected: bool,
    send: Dispatch<S>,
) -> El {
    let d = decision;
    let s = &t.layout.space;
    let ink = &t.kit.c;
    let none = s.none;
    let key = format!("decision-{}", d.id.as_str());
    let outcome = strings::decided(l, d.rule.action);
    let when = strings::ago_in(l, d.ago);
    let call = format!("{} {}", d.tool, d.subject);
    let rule = format!(
        "{} · {}",
        strings::scope(l, &d.rule),
        strings::source_in(l, d.source)
    );
    let id = d.id.clone();
    let chip = action_chip(t, format!("{key}-action"), d.rule.action, outcome, size);
    let call_text = typography::body(t, size, call.clone())
        .key(format!("{key}-call"))
        .truncate()
        .a11y_hidden();
    let rule_text = typography::meta(t, size, rule.clone())
        .key(format!("{key}-rule"))
        .truncate()
        .a11y_hidden();
    let (call_cell, rule_cell) = if wide {
        (call_text, Some(flexible(rule_text, RULE_SHARE, t)))
    } else {
        (
            col()
                .key(format!("{key}-words"))
                .gap(s.xxs)
                .child(call_text)
                .child(rule_text),
            None,
        )
    };
    let el = row()
        .key(key.clone())
        .role("row")
        .label(format!("{outcome} {call}, {rule}, {when}"))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .py(s.xxs)
        .gap(s.sm)
        .center_y()
        .border_sides([none, none, edge(t), none], ink.border_muted)
        .hover_fill(ink.hover)
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenDecision(id.clone())))
        .child(fixed(
            row()
                .key(format!("{key}-outcome"))
                .child(chip)
                .a11y_hidden(),
            OUTCOME_COLUMN,
        ))
        .child(flexible(call_cell, CALL_SHARE, t))
        .children(rule_cell)
        .child(fixed(
            typography::meta(t, size, when)
                .key(format!("{key}-when"))
                .truncate()
                .a11y_hidden(),
            WHEN_COLUMN,
        ));
    if selected {
        el.fill(t.colors.interaction_selected).focus_selected(true)
    } else {
        el
    }
}

pub(super) fn table<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    cx: Cx,
    send: Dispatch<S>,
) -> El {
    let (size, l) = cx;
    let narrowed = model.wide.searching || model.wide.filter != DecisionFilter::All;
    let open = model.wide.selected.as_ref();
    let wide = size.is_wide() && open.is_none();
    let body = col()
        .key(DECISIONS_TABLE_KEY)
        .role("table")
        .label(strings::word(l, W::Decisions))
        .w_full()
        .min_w(t.layout.space.none);
    if model.decisions.is_empty() {
        if narrowed {
            return body.child(
                muted_line(t, "decisions-empty", strings::word(l, W::NoMatches), size)
                    .px(t.layout.space.sm)
                    .py(t.layout.space.md),
            );
        }
        return body.child(
            Empty::new(
                "decisions-empty",
                strings::word(l, W::DecisionsEmpty),
                strings::word(l, W::NoDecisionsLine),
            )
            .glyph(&glyphs::SHIELD_CHECK)
            .build(t, size),
        );
    }
    body.child(head(t, cx, wide)).children(
        model
            .decisions
            .iter()
            .map(|d| line(t, d, (cx, wide), open == Some(&d.id), send)),
    )
}
