//! Governance as grouped Compact content.
//!
//! For a host whose chrome owns the title and the scroll: the filter in
//! force, a refused press, then the decisions on one card per day, each
//! row with the tool, what it acted on, its age and the outcome as a toned
//! mark. One decision is its own page ([`decision_cards`]).

mod decision;
mod look;
mod words;

use chrono::{DateTime, Utc};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::empty_state::Withheld;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_sections::governance::{
    DecisionFilter, DecisionRow, GovernanceIntent, GovernanceLoad, GovernanceState,
};

pub use decision::{DECISION_CARD_KEY, decision_cards};
pub use look::{Day, filter_key, filter_words, outcome_tone, outcome_words};
pub use words::CardWords;

use self::look::{call, day_of, mark, when};
use self::words::CardWords as W;
use crate::compact::{Action, Nothing, skeleton_card};

pub const DECISION_CARDS_KEY: &str = "governance-cards";
pub const FILTER_ROW_KEY: &str = "governance-filter";

/// How a Governance card hands an intent to the host's state.
pub type Send<S> = fn(&mut S, GovernanceIntent);

/// The filters a host offers in its own picker, in order: each with the key
/// its choice carries and its words.
#[must_use]
pub fn filter_choices(locale: Locale) -> [(DecisionFilter, &'static str, &'static str); 3] {
    [
        DecisionFilter::All,
        DecisionFilter::Allowed,
        DecisionFilter::Denied,
    ]
    .map(|filter| {
        (
            filter,
            filter_key(filter),
            filter_words(filter).text(locale),
        )
    })
}

#[must_use]
pub fn filter_title(locale: Locale) -> &'static str {
    W::FilterTitle.text(locale)
}

fn press<S: 'static>(send: Send<S>, intent: GovernanceIntent) -> impl Fn(&mut S) + 'static {
    move |state: &mut S| send(state, intent.clone())
}

fn filter_row<S: 'static>(t: &Tokens, state: &GovernanceState, send: Send<S>) -> El {
    let l = state.locale;
    let shown = filter_words(state.filter).text(l);
    let row = GroupedRow::new(FILTER_ROW_KEY, W::Filter.text(l))
        .meta(shown)
        .chevron()
        .label(format!("{}: {shown}", W::Filter.text(l)))
        .on_press(press(send, GovernanceIntent::ChooseFilter))
        .build(t);
    GroupedCard::new("governance-filter-card", grouped::inset(t, None))
        .rows([row])
        .build(t)
}

fn decision_row<S: 'static>(
    t: &Tokens,
    d: &DecisionRow,
    (now, size, l): (DateTime<Utc>, SizeClass, Locale),
    send: Send<S>,
) -> El {
    let outcome = outcome_words(d.outcome).text(l);
    let age = when(l, d.at, now);
    let said = W::RowSaid.say(
        l,
        &[("outcome", outcome), ("call", &call(d)), ("when", &age)],
    );
    let under = if d.subject.is_empty() {
        age
    } else {
        format!("{} · {age}", d.subject)
    };
    let id = d.id.clone();
    GroupedRow::new(format!("decision-{}", d.id), d.tool.clone())
        .subtitle(under)
        .trailing(mark(
            t,
            format!("decision-{}-outcome", d.id),
            d.outcome,
            l,
            size,
        ))
        .chevron()
        .label(said)
        .on_press(press(send, GovernanceIntent::Open(id)))
        .build(t)
}

fn day_cards<S: 'static>(
    t: &Tokens,
    listed: &[&DecisionRow],
    cx: (DateTime<Utc>, SizeClass, Locale),
    send: Send<S>,
) -> Vec<El> {
    let (now, _, l) = cx;
    let mut days: Vec<(Day, Vec<El>)> = Vec::new();
    for d in listed {
        let day = day_of(d.at, now);
        let el = decision_row(t, d, cx, send);
        match days.last_mut() {
            Some((last, rows)) if *last == day => rows.push(el),
            _ => days.push((day, vec![el])),
        }
    }
    let inset = grouped::inset(t, None);
    days.into_iter()
        .enumerate()
        .flat_map(|(i, (day, rows))| {
            // Why: the host's order may bring a day back (the open
            // session's decisions stand first), so a group is keyed by its
            // place as well as its day.
            let id = format!("governance-day-{i}-{}", day.key());
            [
                grouped::section_label(t, format!("{id}-title"), day.words().text(l)),
                GroupedCard::new(id, inset).rows(rows).build(t),
            ]
        })
        .collect()
}

fn listed<S: 'static>(
    t: &Tokens,
    state: &GovernanceState,
    (now, size): (DateTime<Utc>, SizeClass),
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let rows = state.listed(None);
    let mut out = vec![filter_row(t, state, send)];
    if rows.is_empty() {
        let (glyph, title, next) = if state.narrowed() {
            (&kit_glyphs::SEARCH, W::NoMatch.text(l), "")
        } else {
            (&glyphs::SCALES, W::EmptyTitle.text(l), W::EmptyNext.text(l))
        };
        out.push(
            Nothing {
                key: "governance-empty",
                glyph,
                title,
                next,
            }
            .build(t),
        );
        return out;
    }
    out.extend(day_cards(t, &rows, (now, size, l), send));
    if state.more() {
        out.push(
            Action {
                key: "governance-more",
                words: W::More.text(l),
                kind: ButtonKind::Secondary,
                busy: state.reading_older,
                disabled: false,
            }
            .build(t, size, press(send, GovernanceIntent::More)),
        );
    }
    out
}

fn by_load<S: 'static>(
    t: &Tokens,
    state: &GovernanceState,
    (now, size): (DateTime<Utc>, SizeClass),
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let say = |key: W| key.text(l).to_owned();
    let again = || press(send, GovernanceIntent::Refresh);
    match state.load() {
        GovernanceLoad::Loading => {
            vec![skeleton_card(
                t,
                "governance-loading",
                W::Loading.text(l),
                None,
            )]
        },
        GovernanceLoad::Failed { cause } => vec![
            Callout::new(
                "governance-failed",
                CalloutTone::Danger,
                say(W::Unavailable),
                cause,
            )
            .size_class(size)
            .action_keyed(
                "governance-retry",
                ButtonKind::Secondary,
                W::Retry.text(l),
                again(),
            )
            .build(t),
        ],
        GovernanceLoad::Refused { reason } => vec![
            Withheld::new(
                "governance-refused",
                &glyphs::SCALES,
                say(W::NotHere),
                reason,
            )
            .build(t),
        ],
        GovernanceLoad::Stale { since, cause } => {
            let age = when(l, since, now);
            let words = W::StaleSince.say(l, &[("when", &age), ("cause", &cause)]);
            let mut out = vec![
                InlineNotice::new("governance-stale", words)
                    .size_class(size)
                    .action_keyed("governance-refresh", W::Refresh.text(l), again())
                    .build(t),
            ];
            out.extend(listed(t, state, (now, size), send));
            out
        },
        GovernanceLoad::Ready | GovernanceLoad::Empty => listed(t, state, (now, size), send),
    }
}

// Why: `now` is the host's clock; a view never reads one.
pub fn decisions_cards<S: 'static>(
    t: &Tokens,
    state: &GovernanceState,
    now: DateTime<Utc>,
    size: SizeClass,
    send: Send<S>,
) -> Vec<El> {
    let l = state.locale;
    let mut out = Vec::new();
    if let Some(problem) = &state.notice {
        let words = W::NotDone.say(l, &[("cause", &problem.text(l))]);
        out.push(
            InlineNotice::new("governance-notice", words)
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Polite),
        );
    }
    out.push(
        col()
            .key(DECISION_CARDS_KEY)
            .role("region")
            .label(W::Decisions.text(l))
            .w_full()
            .gap(t.layout.space.sm)
            .children(by_load(t, state, (now, size), send)),
    );
    out
}
