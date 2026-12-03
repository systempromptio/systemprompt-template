//! The Activity tab: what the Brain gave each agent run and what it held back.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{Empty, loading};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::tabs::segmented::SegmentedProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};

use super::cards::small;
use super::model::{BrainPage, CoreRead, DisputeReason, Recall, RecallAudience, RecallDay};
use super::strings::BrainWords as W;
use super::{BrainIntent, Dispatch, strings};
use crate::drive::ago_words;
use crate::governance::muted_line;

pub(super) const RECALLS_KEY: &str = "brain-recalls";
const LOADING_ROWS: usize = 4;

fn audience<S: 'static>(t: &Tokens, page: &BrainPage, send: Dispatch<S>) -> El {
    let locale = page.locale;
    let options = RecallAudience::ALL
        .iter()
        .map(|a| strings::audience(locale, *a).to_owned())
        .collect();
    let picked = RecallAudience::ALL.iter().position(|a| *a == page.audience);
    SegmentedProps::new("brain-audience", W::Audience.text(locale), options)
        .selected(picked)
        .view(t, move |state: &mut S, index: usize| {
            if let Some(audience) = RecallAudience::ALL.get(index) {
                send(state, BrainIntent::Audience(*audience));
            }
        })
}

fn opened<S: 'static>(
    t: &Tokens,
    recall: &Recall,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let given = recall.injected.iter().map(|fact| {
        let said = if fact.cited { W::Cited } else { W::Ignored };
        ListRow::new(
            format!("given-{}", fact.id.as_str()),
            fact.statement.clone(),
        )
        .meta(said.text(locale))
        .trailing(small(
            t,
            ("wrong", W::WasWrong.text(locale), ButtonKind::Ghost),
            (false, false),
            size,
            (
                send,
                BrainIntent::Dispute(fact.id.clone(), DisputeReason::Wrong),
            ),
        ))
        .size_class(size)
        .build(t)
    });
    let held = recall.withheld.iter().map(|fact| {
        ListRow::new(format!("held-{}", fact.id.as_str()), fact.statement.clone())
            .subtitle(strings::withheld(locale, fact.reason))
            .size_class(size)
            .build(t)
    });
    col()
        .key(format!("recall-open-{}", recall.id.as_str()))
        .w_full()
        .child(
            SectionHeader::new("given-head", W::Injected.text(locale))
                .level(3)
                .count(recall.injected.len())
                .build(t),
        )
        .children(given)
        .child(
            SectionHeader::new("held-head", W::WithheldHead.text(locale))
                .level(3)
                .count(recall.withheld.len())
                .build(t),
        )
        .children(held)
}

fn day<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    day: &RecallDay,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let locale = page.locale;
    let mut root = col()
        .key(format!("recall-day-{}", day.day))
        .role("list")
        .label(day.day.clone())
        .w_full()
        .child(
            SectionHeader::new("day-head", day.day.clone())
                .count(day.recalls.len())
                .build(t),
        );
    for recall in &day.recalls {
        let id = recall.id.clone();
        let open = page.open_recall.as_ref() == Some(&recall.id);
        root = root.child(
            ListRow::new(
                format!("recall-{}", recall.id.as_str()),
                strings::recall_line(locale, &recall.client, &recall.session),
            )
            .subtitle(strings::recall_counts(
                locale,
                recall.injected.len(),
                recall.withheld.len(),
            ))
            .meta(ago_words(locale, recall.when.ago_ms))
            .selected(open)
            .tall()
            .size_class(size)
            .on_press(move |state: &mut S| send(state, BrainIntent::OpenRecall(id.clone())))
            .build(t),
        );
        if open {
            root = root.child(opened(t, recall, (size, locale), send));
        }
    }
    root
}

pub(super) fn activity<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let mut out = Vec::new();
    if page.admin {
        out.push(audience(t, page, send));
    }
    let body = match &page.recalls {
        CoreRead::NotAvailable => Empty::new(
            RECALLS_KEY,
            W::TabActivity.text(locale),
            W::RecallsLater.text(locale),
        )
        .build(t, size),
        CoreRead::Read(Load::Idle | Load::Loading) => {
            loading(t, RECALLS_KEY, (RowKind::Subtitled, LOADING_ROWS), locale)
        },
        CoreRead::Read(Load::Failed(failure)) => {
            muted_line(t, RECALLS_KEY, strings::failure(locale, *failure), size)
        },
        CoreRead::Read(Load::Ready(days)) if days.is_empty() => Empty::new(
            RECALLS_KEY,
            W::TabActivity.text(locale),
            W::RecallsEmpty.text(locale),
        )
        .build(t, size),
        CoreRead::Read(Load::Ready(days)) => col()
            .key(RECALLS_KEY)
            .w_full()
            .gap(t.layout.space.md)
            .children(days.iter().map(|d| day(t, page, d, size, send))),
    };
    out.push(body);
    out
}
