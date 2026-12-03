//! Governance where it holds the centre column, on the page scaffold: the
//! page's title and one line on what it holds, a toolbar with the search
//! field and the filters for what was allowed, what was denied and what
//! this session asked, then the rules in force in a leading column and the
//! decisions as a table in a card beside them. A row opens its decision in
//! the working pane. While the page loads, fails or is refused, and at
//! Compact, it is the detail.

use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::page::{Page, Place, Toolbar};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};

use super::detail::{detail, rules};
use super::model::DecisionFilter;
use super::states::{stale_line_in, touch_height};
use super::strings::{self, GovernanceWords as W};
use super::table::{Cx, table};
use super::{
    Dispatch, GOVERNANCE_KEY, GovernanceDetail, GovernanceHost, GovernanceIntent, PageLoad,
};

pub use super::table::DECISIONS_TABLE_KEY;

pub const DECISION_SEARCH_KEY: &str = "governance-search";

// Why: the rules column reads a rule per line and the decisions want the
// room; the two share the page's width one to two.
const RULES_SHARE: f32 = 1.0;
const DECISIONS_SHARE: f32 = 2.0;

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
    let filters = row()
        .key("governance-filters")
        .role("group")
        .label(strings::word(l, W::Filters))
        .gap(s.xs)
        .flex_wrap()
        .children(chips.into_iter().map(|(key, words, intent, which)| {
            filter(t, (key, words, intent), now == which, cx, send)
        }));
    Toolbar::new("governance-find")
        .search(field)
        .filter(filters)
        .size_class(size)
        .locale(l)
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
    let decisions = Card::new("governance-decisions-card")
        .child(table(t, model, cx, host.send))
        .build(t);
    let columns = row()
        .key("governance-columns")
        .w_full()
        .gap(s.lg)
        .child(
            col()
                .key("governance-leading")
                .grow(RULES_SHARE)
                .shrink()
                .min_w(s.none)
                .child(rules(t, model, size, host.send)),
        )
        .child(
            col()
                .key("governance-trailing")
                .grow(DECISIONS_SHARE)
                .shrink()
                .min_w(s.none)
                .gap(s.sm)
                .child(
                    SectionHeader::new(
                        "governance-decisions-title",
                        strings::word(l, W::Decisions),
                    )
                    .build(t),
                )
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
