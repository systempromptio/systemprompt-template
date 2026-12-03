//! Governance where it holds the centre column: the rules in force in a
//! leading column and the decisions as a table beside them, under a search
//! field and the filters for what was allowed, what was denied and what
//! this session asked. A row opens its decision in the working pane. While
//! the page loads, fails or is refused, and at Compact, it is the detail.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::detail::{detail, rules};
use super::model::DecisionFilter;
use super::rows::action_chip;
use super::states::{muted_line, stale_line_in, touch_height, two_line_height};
use super::strings::{self, GovernanceWords as W};
use super::{
    Dispatch, GOVERNANCE_KEY, GovernanceDetail, GovernanceHost, GovernanceIntent, GovernorDecision,
    PageLoad,
};

pub const DECISION_SEARCH_KEY: &str = "governance-search";
pub const DECISIONS_TABLE_KEY: &str = "governance-table";

// Why: the call and the rule share the row's width two to one with the
// outcome and the age, which are short.
const WIDE_CELL: f32 = 2.0;
const NARROW_CELL: f32 = 1.0;

type Cx = (SizeClass, Locale);

fn filter<S: 'static>(
    t: &Tokens,
    (key, words, intent): (&str, W, GovernanceIntent),
    on: bool,
    (size, l): Cx,
    send: Dispatch<S>,
) -> El {
    Chip::new(format!("governance-filter-{key}"), strings::word(l, words))
        .size(ChipSize::Md)
        .selected(on)
        .size_class(size)
        .on_press(move |state: &mut S| send(state, intent.clone()))
        .build(t)
        .min_h(touch_height(t, size))
}

fn find<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    edit: &TextEdit,
    host: GovernanceHost<S>,
    cx: Cx,
) -> El {
    let s = &t.layout.space;
    let (size, l) = cx;
    let send = host.send;
    let field = TextFieldProps::new(DECISION_SEARCH_KEY, strings::word(l, W::Search))
        .labelless()
        .placeholder(strings::word(l, W::SearchHint))
        .view_with(t, edit, host.search, |input| {
            input.on_submit(move |state: &mut S, _| {
                send(state, GovernanceIntent::SearchDecisions);
            })
        })
        .min_h(touch_height(t, size));
    let now = model.wide.filter;
    let chips = [
        (
            "all",
            W::FilterAll,
            GovernanceIntent::ShowAllDecisions,
            DecisionFilter::All,
        ),
        (
            "allowed",
            W::Allowed,
            GovernanceIntent::ShowAllowed,
            DecisionFilter::Allowed,
        ),
        (
            "denied",
            W::Denied,
            GovernanceIntent::ShowDenied,
            DecisionFilter::Denied,
        ),
        (
            "session",
            W::FilterSession,
            GovernanceIntent::ShowThisSession,
            DecisionFilter::Session,
        ),
    ];
    col()
        .key("governance-find")
        .role("search")
        .label(strings::word(l, W::Search))
        .w_full()
        .gap(s.xs)
        .child(field)
        .child(
            row()
                .key("governance-filters")
                .role("group")
                .label(strings::word(l, W::Filters))
                .w_full()
                .gap(s.xs)
                .flex_wrap()
                .children(chips.into_iter().map(|(key, words, intent, which)| {
                    filter(t, (key, words, intent), now == which, cx, send)
                })),
        )
}

fn cell(el: El, share: f32, t: &Tokens) -> El {
    el.grow(share)
        .shrink()
        .min_w(t.layout.space.none)
        .truncate()
}

fn head(t: &Tokens, (size, l): Cx) -> El {
    let s = &t.layout.space;
    let name = |key: &str, words: W, share: f32| {
        cell(
            typography::meta(t, size, strings::word(l, words))
                .key(format!("governance-col-{key}"))
                .role("columnheader"),
            share,
            t,
        )
    };
    row()
        .key("governance-table-head")
        .role("row")
        .w_full()
        .px(s.md)
        .gap(s.sm)
        .center_y()
        .child(name("outcome", W::ColOutcome, NARROW_CELL))
        .child(name("call", W::ColCall, WIDE_CELL))
        .child(name("rule", W::ColRule, WIDE_CELL))
        .child(name("when", W::ColWhen, NARROW_CELL))
}

fn line<S: 'static>(t: &Tokens, d: &GovernorDecision, (size, l): Cx, send: Dispatch<S>) -> El {
    let s = &t.layout.space;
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
        .radius(t.layout.control_radius)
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

fn table<S: 'static>(t: &Tokens, model: &GovernanceDetail, cx: Cx, send: Dispatch<S>) -> El {
    let (size, l) = cx;
    let narrowed = model.wide.searching || model.wide.filter != DecisionFilter::All;
    let body = col()
        .key(DECISIONS_TABLE_KEY)
        .role("table")
        .label(strings::word(l, W::Decisions))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(head(t, cx));
    if model.decisions.is_empty() {
        let words = if narrowed {
            W::NoMatches
        } else {
            W::NoDecisions
        };
        return body.child(muted_line(
            t,
            "decisions-empty",
            strings::word(l, words),
            size,
        ));
    }
    body.children(model.decisions.iter().map(|d| line(t, d, cx, send)))
}

pub fn governance_centre<S: 'static>(
    t: &Tokens,
    model: &GovernanceDetail,
    edit: &TextEdit,
    host: GovernanceHost<S>,
    size: SizeClass,
) -> El {
    let l = model.line.locale;
    let listed = matches!(
        model.load,
        PageLoad::Offline | PageLoad::Ready | PageLoad::Empty | PageLoad::Stale { .. }
    );
    if size.is_compact() || !listed || strings::not_admitted(l, model.admission).is_some() {
        return detail(t, model, size, host.send);
    }
    let s = &t.layout.space;
    let cx = (size, l);
    let stale = match &model.load {
        PageLoad::Stale { since, cause } => Some(stale_line_in(
            t,
            "governance-stale",
            (*since, cause),
            size,
            l,
        )),
        _ => None,
    };
    let columns = row()
        .key("governance-columns")
        .w_full()
        .gap(s.lg)
        .child(
            col()
                .key("governance-leading")
                .grow(NARROW_CELL)
                .shrink()
                .min_w(s.none)
                .child(rules(t, model, size, host.send)),
        )
        .child(
            col()
                .key("governance-trailing")
                .grow(WIDE_CELL)
                .shrink()
                .min_w(s.none)
                .gap(s.md)
                .child(
                    SectionHeader::new(
                        "governance-decisions-title",
                        strings::word(l, W::Decisions),
                    )
                    .build(t)
                    .a11y_hidden(),
                )
                .child(find(t, model, edit, host, cx))
                .child(table(t, model, cx, host.send)),
        );
    col()
        .key(GOVERNANCE_KEY)
        .role("region")
        .label(strings::word(l, W::Detail))
        .w_full()
        .px(s.lg)
        .py(s.md)
        .gap(s.lg)
        .children(stale)
        .child(columns)
}
