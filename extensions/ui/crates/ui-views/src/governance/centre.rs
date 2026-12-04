//! Governance where it holds the centre column, on the page scaffold: the
//! page's title and one line on what it holds, a toolbar with the search
//! field, a segmented switch for every, allowed or denied decision and a
//! separate toggle for this session's, then two section cards under one
//! heading style: the rules in force and the decisions as a table. The rules
//! stand over the decisions at every width, so the table always has the
//! page's width and never squeezes beside a pane. A row opens
//! its decision in the working pane. While the page loads, fails or is
//! refused, and at Compact, it is the detail.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::page::{Page, Place, Toolbar};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::detail::detail;
use super::model::DecisionFilter;
use super::rows::rule_row;
use super::states::{stale_line_in, touch_height};
use super::strings::{self, GovernanceWords as W};
use super::table::{Cx, table};
use super::{
    Dispatch, GOVERNANCE_KEY, GovernanceDetail, GovernanceHost, GovernanceIntent, PageLoad,
};

pub use super::table::DECISIONS_TABLE_KEY;

pub const DECISION_SEARCH_KEY: &str = "governance-search";

// Why: the search field keeps room for a few words of a query; below it
// the toolbar wraps the switch onto the next line rather than squeezing
// the field to a stub.
const SEARCH_MIN: f32 = 240.0;

// Why: the outcome switch's segments in order, and the filter each picks.
const OUTCOMES: [(W, DecisionFilter, GovernanceIntent); 3] = [
    (
        W::FilterAll,
        DecisionFilter::All,
        GovernanceIntent::ShowAllDecisions,
    ),
    (
        W::Allowed,
        DecisionFilter::Allowed,
        GovernanceIntent::ShowAllowed,
    ),
    (
        W::Denied,
        DecisionFilter::Denied,
        GovernanceIntent::ShowDenied,
    ),
];

fn outcomes<S: 'static>(t: &Tokens, now: DecisionFilter, l: Locale, send: Dispatch<S>) -> El {
    let options = OUTCOMES
        .iter()
        .map(|(words, _, _)| strings::word(l, *words).to_owned())
        .collect();
    let selected = OUTCOMES.iter().position(|(_, which, _)| *which == now);
    SegmentedProps::new(
        "governance-filter-outcome",
        strings::word(l, W::Filters),
        options,
    )
    .selected(selected)
    .view(t, move |state: &mut S, index: usize| {
        if let Some((_, _, intent)) = OUTCOMES.get(index) {
            send(state, intent.clone());
        }
    })
}

// Why: this session's decisions are a scope, not an outcome, so they are a
// toggle of their own beside the switch; pressing it again shows every
// decision.
fn session<S: 'static>(t: &Tokens, now: DecisionFilter, (size, l): Cx, send: Dispatch<S>) -> El {
    let on = now == DecisionFilter::Session;
    let intent = if on {
        GovernanceIntent::ShowAllDecisions
    } else {
        GovernanceIntent::ShowThisSession
    };
    Chip::new(
        "governance-filter-session",
        strings::word(l, W::FilterSession),
    )
    .size(ChipSize::Md)
    .selected(on)
    // Why: off, the scope reads as a quiet ghost beside the switch's filled
    // track rather than a second grey control; on, it takes the selection
    // tint, accent ink and medium weight as every chosen chip does.
    .quiet(!on)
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
        .min_h(touch_height(t, size))
        .min_w(SEARCH_MIN);
    let now = model.wide.filter;
    let filters = row()
        .key("governance-filters")
        .role("group")
        .label(strings::word(l, W::Filters))
        .gap(s.md)
        .center_y()
        .flex_wrap()
        .child(outcomes(t, now, l, send))
        .child(session(t, now, cx, send));
    Toolbar::new("governance-find")
        .search(field)
        .filter(filters)
        .size_class(size)
        .locale(l)
        .build(t)
}

// Why: no rules of the session's own is a state to design, not a stray
// line: it says the instance default holds and leads to where rules are
// written, on the card's own padding rather than as a card within a card.
fn rules_card<S: 'static>(t: &Tokens, model: &GovernanceDetail, cx: Cx, send: Dispatch<S>) -> El {
    let (size, l) = cx;
    let card = Card::new("governance-rules-card").title(strings::word(l, W::Rules), None);
    if model.applied.is_empty() {
        let open = ButtonProps::new("governance-open-rules", strings::word(l, W::CmdRules))
            .kind(ButtonKind::Secondary)
            .view(t, move |state: &mut S| {
                send(state, GovernanceIntent::OpenRules);
            })
            .min_h(touch_height(t, size));
        let s = &t.layout.space;
        let title = strings::word(l, W::RulesDefault);
        return card
            .child(
                col()
                    .key("rules-empty")
                    .role("status")
                    .label(title)
                    .w_full()
                    .min_w(s.none)
                    .gap(s.xs)
                    .items_start()
                    .child(
                        // Why: the card's title is the one heading; the
                        // state under it reads as body text, not a second
                        // bold heading at almost the same size.
                        typography::body(t, size, title)
                            .key("rules-empty-title")
                            .wrap(),
                    )
                    .child(
                        typography::meta(t, size, strings::word(l, W::NoRules))
                            .key("rules-empty-line")
                            .wrap()
                            .w_full(),
                    )
                    .child(row().key("rules-empty-action").pt(s.xs).child(open)),
            )
            .build(t);
    }
    card.child(
        col()
            .key("governance-rules")
            .role("list")
            .label(strings::word(l, W::Rules))
            .w_full()
            .children(model.applied.iter().map(|a| rule_row(t, a, cx, send))),
    )
    .build(t)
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
    let rules = rules_card(t, model, cx, host.send);
    let heading = strings::word(l, W::Decisions);
    let decisions = col()
        .key("governance-decisions-card")
        .role("group")
        .label(heading)
        .w_full()
        .min_w(s.none)
        .gap(s.xs)
        .child(
            // Why: the heading stands on the table's and the cards' leading
            // edge, as the page's other section headings do.
            row().key("head").child(
                typography::section_title(t, SizeClass::Regular, heading)
                    .key("title")
                    .a11y_hidden(),
            ),
        )
        .child(table(t, model, cx, host.send));
    // Why: side by side the rules card squeezed the table to a few letters
    // a column once the working pane opened; stacked, both keep the width.
    let columns = col()
        .key("governance-columns")
        .w_full()
        .min_w(s.none)
        .gap(s.lg)
        .child(
            col()
                .key("governance-leading")
                .w_full()
                .min_w(s.none)
                .child(rules),
        )
        .child(
            col()
                .key("governance-trailing")
                .w_full()
                .min_w(s.none)
                .child(decisions),
        );
    Page::new(GOVERNANCE_KEY, strings::word(l, W::Line))
        .description(strings::word(l, W::Summary))
        .toolbar(find(t, model, edit, host, cx))
        .children(stale)
        .child(columns)
        .place(Place::Centre)
        .size_class(size)
        .locale(l)
        .build(t)
}
