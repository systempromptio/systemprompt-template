//! The facts as grouped Compact content: the search and the filter in
//! force, the facts on one card with each one's subject, age and status, and
//! the way to more of them and to a new one.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, el};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_sections::brain::{BrainIntent, BrainLoad, BrainState, FactRow};
use systemprompt_ui_sections::chrome::PageChrome;

use super::look::{mark, status_words, when};
use super::words::BrainCards as W;
use super::{At, Section, action, press};
use crate::compact::{empty_line, skeleton_card};

pub const FILTER_ROW_KEY: &str = "brain-filter";
pub const SEARCH_KEY: &str = "brain-search";
pub const ADD_KEY: &str = "brain-add";

fn filter_words(state: &BrainState) -> String {
    let l = state.locale;
    match state.filter.statuses.as_slice() {
        [] => W::FilterAll.text(l).to_owned(),
        [one] => status_words(*one).text(l).to_owned(),
        many => W::FilterSome.say(l, &[("count", &many.len().to_string())]),
    }
}

fn filter_row<S: 'static>(t: &Tokens, state: &BrainState, host: Section<S>) -> El {
    let l = state.locale;
    let shown = filter_words(state);
    let row = GroupedRow::new(FILTER_ROW_KEY, W::Filter.text(l))
        .meta(shown.clone())
        .chevron()
        .label(format!("{}: {shown}", W::Filter.text(l)))
        .on_press(press(host, BrainIntent::ChooseFilter))
        .build(t);
    GroupedCard::new("brain-filter-card", grouped::inset(t, None))
        .rows([row])
        .build(t)
}

fn search<S: 'static>(t: &Tokens, state: &BrainState, _size: SizeClass, host: Section<S>) -> El {
    let l = state.locale;
    let field = TextFieldProps::new(SEARCH_KEY, W::Search.text(l))
        .labelless()
        .placeholder(W::SearchHint.text(l))
        .leading_icon(&kit_glyphs::SEARCH)
        .soft()
        .view_with(
            t,
            &state.search,
            move |s: &mut S| &mut (host.state)(s).search,
            |input| input.on_submit(move |s: &mut S, _| (host.send)(s, BrainIntent::Search)),
        );
    el().key("brain-search-row").w_full().child(field)
}

fn fact_row<S: 'static>(t: &Tokens, fact: &FactRow, (now, size, l): At, host: Section<S>) -> El {
    let status = status_words(fact.status).text(l);
    let age = when(l, fact.updated, now);
    let said = W::RowSaid.say(
        l,
        &[
            ("status", status),
            ("statement", &fact.statement),
            ("when", &age),
        ],
    );
    let under = if fact.pinned {
        format!("{} · {} · {age}", W::Pinned.text(l), fact.subject)
    } else {
        format!("{} · {age}", fact.subject)
    };
    GroupedRow::new(format!("fact-{}", fact.id), fact.statement.clone())
        .title_lines(2)
        .subtitle(under)
        .trailing(mark(
            t,
            format!("fact-{}-status", fact.id),
            fact.status,
            l,
            size,
        ))
        .chevron()
        .label(said)
        .on_press(press(host, BrainIntent::Open(fact.id.clone())))
        .build(t)
}

fn listed<S: 'static>(t: &Tokens, state: &BrainState, at: At, host: Section<S>) -> Vec<El> {
    let (_, size, l) = at;
    let rows = state.listed();
    let mut out = vec![search(t, state, size, host), filter_row(t, state, host)];
    if rows.is_empty() {
        let words = if state.narrowed() {
            W::NoMatch.text(l).to_owned()
        } else {
            format!("{} {}", W::EmptyTitle.text(l), W::EmptyNext.text(l))
        };
        out.push(empty_line(t, "brain-empty", words));
    } else {
        let rows = rows.into_iter().map(|fact| fact_row(t, fact, at, host));
        out.push(
            GroupedCard::new("brain-fact-rows", grouped::inset(t, None))
                .rows(rows)
                .build(t),
        );
    }
    if state.more() {
        out.push(action(
            t,
            ("brain-more", W::More.text(l), ButtonKind::Secondary),
            (state.reading_more, false, size),
            host,
            BrainIntent::More,
        ));
    }
    // Why: a host whose bar holds the page's create action draws it there.
    if state.chrome == PageChrome::InPage {
        out.push(action(
            t,
            (ADD_KEY, W::AddFact.text(l), ButtonKind::Primary),
            (false, false, size),
            host,
            BrainIntent::AddFact,
        ));
    }
    out
}

pub(super) fn facts<S: 'static>(
    t: &Tokens,
    state: &BrainState,
    at: At,
    host: Section<S>,
) -> Vec<El> {
    let (now, size, l) = at;
    let retry = |key: &'static str, words: &'static str| {
        let look = (key, words, ButtonKind::Secondary);
        action(t, look, (false, false, size), host, BrainIntent::Refresh)
    };
    match state.load() {
        BrainLoad::Loading => vec![skeleton_card(t, "brain-loading", W::Loading.text(l), None)],
        BrainLoad::Failed { cause } => vec![
            Callout::new(
                "brain-failed",
                CalloutTone::Danger,
                W::Unavailable.text(l).to_owned(),
                cause,
            )
            .size_class(size)
            .build(t),
            retry("brain-retry", W::Retry.text(l)),
        ],
        BrainLoad::Stale { since, cause } => {
            let age = when(l, since, now);
            let words = W::StaleSince.say(l, &[("when", &age), ("cause", &cause)]);
            let mut out = vec![
                InlineNotice::new("brain-stale", words)
                    .size_class(size)
                    .build(t),
                retry("brain-refresh", W::Refresh.text(l)),
            ];
            out.extend(listed(t, state, at, host));
            out
        },
        BrainLoad::Ready | BrainLoad::Empty | BrainLoad::Refused { .. } => {
            listed(t, state, at, host)
        },
    }
}
