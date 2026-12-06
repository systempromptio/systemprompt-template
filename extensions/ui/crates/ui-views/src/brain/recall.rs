//! One recall opened: the facts given to the agent with what became of each,
//! and how many were held back for each reason.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale, Plural};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::model::{BrainPage, RecallFact, RecallOpen, RecallOutcome};
use super::page::read_state;
use super::strings::{BrainWords as W, MoreWords as M, count};
use super::{BrainIntent, Dispatch, strings};
use crate::drive::states::button;
use crate::governance::muted_line;
use crate::transcript::RowRef;

const LOADING_ROWS: usize = 2;

fn outcome(outcome: RecallOutcome, locale: Locale) -> &'static str {
    match outcome {
        RecallOutcome::Cited => M::CitedWord.text(locale),
        RecallOutcome::Corrected => M::CorrectedWord.text(locale),
        RecallOutcome::Unused => W::Ignored.text(locale),
    }
}

fn given<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    fact: &RecallFact,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    if !fact.readable() {
        return muted_line(
            t,
            &format!("given-{}", fact.id.as_str()),
            M::GoneFact.text(locale),
            size,
        );
    }
    let id = fact.id.clone();
    let said = if fact.kind.is_empty() {
        outcome(fact.outcome, locale).to_owned()
    } else {
        format!(
            "{} · {}",
            page.kind_name(&fact.kind),
            outcome(fact.outcome, locale)
        )
    };
    ListRow::new(
        format!("given-{}", fact.id.as_str()),
        fact.statement.clone(),
    )
    .subtitle(said)
    .trailing({
        let target = fact.id.clone();
        let props = ButtonProps::new(
            format!("wrong-{}", fact.id.as_str()),
            W::WasWrong.text(locale),
        )
        .kind(ButtonKind::Secondary);
        button(t, &props, size, move |state: &mut S| {
            send(state, BrainIntent::OpenFact(target.clone()));
            send(state, BrainIntent::AskDispute(target.clone()));
        })
    })
    .tall()
    .size_class(size)
    .on_press(move |state: &mut S| send(state, BrainIntent::OpenFact(id.clone())))
    .build(t)
}

fn body<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    open: &RecallOpen,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let mut out = vec![
        SectionHeader::new("given-head", W::Injected.text(locale))
            .level(3)
            .count(open.given.len())
            .build(t),
    ];
    if open.given.is_empty() {
        out.push(muted_line(
            t,
            "given-none",
            M::NothingGiven.text(locale),
            size,
        ));
    }
    out.extend(
        open.given
            .iter()
            .map(|fact| given(t, page, fact, (size, locale), send)),
    );
    let held: u32 = open.withheld.iter().map(|w| w.count).sum();
    out.push(
        SectionHeader::new("held-head", W::WithheldHead.text(locale))
            .level(3)
            .count(usize::try_from(held).unwrap_or(usize::MAX))
            .build(t),
    );
    if open.withheld.is_empty() {
        out.push(muted_line(
            t,
            "held-none",
            M::NothingHeld.text(locale),
            size,
        ));
    }
    out.extend(open.withheld.iter().enumerate().map(|(i, w)| {
        let n = usize::try_from(w.count).unwrap_or(usize::MAX);
        let reason = strings::withheld(locale, w.reason);
        let mut chars = reason.chars();
        let said: String = chars
            .next()
            .map(|c| c.to_uppercase().chain(chars).collect())
            .unwrap_or_default();
        let held = Plural::new(M::FactsHeldOne, M::FactsHeld).key(locale, u64::from(w.count));
        ListRow::new(format!("held-{i}"), said)
            .meta(held.say(locale, &[("count", &count(locale, n))]))
            .size_class(size)
            .build(t)
    }));
    out
}

pub(super) fn opened<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (id, session, open): (&RowRef, &str, &Load<RecallOpen>),
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let inner = col().key("recall-body").w_full().gap(t.layout.space.xxs);
    let inner = match read_state(t, "recall-open", open, (size, locale), (LOADING_ROWS, send)) {
        Some(state) => inner.child(state),
        None => match open {
            Load::Ready(open) => inner.children(body(t, page, open, (size, locale), send)),
            _ => inner,
        },
    };
    let s = &t.layout.space;
    col()
        .key(format!("recall-open-{}", id.as_str()))
        .w_full()
        .px(s.md)
        .py(s.sm)
        .gap(s.xs)
        .child(
            typography::meta(t, size, M::SessionLine.say(locale, &[("session", session)])).wrap(),
        )
        .child(inner)
}
