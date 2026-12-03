//! The decisions table of the Governance centre: a header row of column
//! names in the small medium step over the hairline, then one row per
//! decision, ruled off from the next, taking the hover overlay under the
//! pointer and opening its decision in the working pane when pressed.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row, text};
use systemprompt_ui_components::typography;

use super::model::DecisionFilter;
use super::rows::action_chip;
use super::states::{muted_line, two_line_height};
use super::strings::{self, GovernanceWords as W};
use super::{Dispatch, GovernanceDetail, GovernanceIntent, GovernorDecision};

pub const DECISIONS_TABLE_KEY: &str = "governance-table";

// Why: the call and the rule share the row's width two to one with the
// outcome and the age, which are short.
const WIDE_CELL: f32 = 2.0;
const NARROW_CELL: f32 = 1.0;

pub(super) type Cx = (SizeClass, Locale);

fn cell(el: El, share: f32, t: &Tokens) -> El {
    el.grow(share)
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
}

// Why: the header labels the columns rather than reading as a row of
// data: the small medium step in the muted ink, at the row's height, over
// the hairline in the base border, in the same cells the rows use so every
// name stands over its column.
fn head(t: &Tokens, (size, l): Cx) -> El {
    let s = &t.layout.space;
    let c = &t.kit.c;
    let name = |key: &str, words: W, share: f32| {
        let words = strings::word(l, words);
        cell(
            text(words.to_owned())
                .key(format!("governance-col-{key}"))
                .role("columnheader")
                .label(words.to_owned())
                .font(t.kit.ty.small_medium)
                .color(c.text_muted),
            share,
            t,
        )
    };
    row()
        .key("governance-table-head")
        .role("row")
        .w_full()
        .min_h(size.row_height(t))
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .border_sides([s.none, s.none, t.layout.hairline, s.none], c.border_base)
        .child(name("outcome", W::ColOutcome, NARROW_CELL))
        .child(name("call", W::ColCall, WIDE_CELL))
        .child(name("rule", W::ColRule, WIDE_CELL))
        .child(name("when", W::ColWhen, NARROW_CELL))
}

fn line<S: 'static>(t: &Tokens, d: &GovernorDecision, (size, l): Cx, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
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
    row()
        .key(key.clone())
        .role("row")
        .label(format!("{outcome} {call}, {rule}, {when}"))
        .focusable(true)
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .border_sides([none, none, t.layout.hairline, none], t.kit.c.border_muted)
        .hover_fill(t.kit.c.hover)
        .on_press(move |state: &mut S| send(state, GovernanceIntent::OpenDecision(id.clone())))
        .child(
            row()
                .grow(NARROW_CELL)
                .shrink()
                .min_w(s.none)
                .child(chip)
                .a11y_hidden(),
        )
        .child(cell(
            typography::body(t, size, call)
                .key(format!("{key}-call"))
                .a11y_hidden(),
            WIDE_CELL,
            t,
        ))
        .child(cell(
            typography::meta(t, size, rule)
                .key(format!("{key}-rule"))
                .a11y_hidden(),
            WIDE_CELL,
            t,
        ))
        .child(cell(
            typography::meta(t, size, when)
                .key(format!("{key}-when"))
                .a11y_hidden(),
            NARROW_CELL,
            t,
        ))
}

pub(super) fn table<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    cx: Cx,
    send: Dispatch<S>,
) -> El {
    let (size, l) = cx;
    let narrowed = model.wide.searching || model.wide.filter != DecisionFilter::All;
    let body = col()
        .key(DECISIONS_TABLE_KEY)
        .role("table")
        .label(strings::word(l, W::Decisions))
        .w_full()
        .child(head(t, cx));
    if model.decisions.is_empty() {
        let words = if narrowed {
            W::NoMatches
        } else {
            W::NoDecisions
        };
        return body.child(
            muted_line(t, "decisions-empty", strings::word(l, words), size).px(t.layout.space.md),
        );
    }
    body.children(model.decisions.iter().map(|d| line(t, d, cx, send)))
}
