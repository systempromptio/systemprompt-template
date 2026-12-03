//! The Overview tab: headline figures and the health of each kind.

use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::card_grid::{CardGrid, GridCard};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{DataTable, TableColumn, figure};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::cards::room;
use super::model::{BrainOverview, BrainPage, KindHealth};
use super::page::fact_state;
use super::strings::BrainWords as W;
use super::{BrainIntent, Dispatch};
use crate::transcript::RowRef;

pub(super) const OVERVIEW_KEY: &str = "brain-overview";
const FIGURE_MIN: f32 = 180.0;

fn measured(value: Option<String>, locale: Locale) -> String {
    value.unwrap_or_else(|| W::NotMeasured.text(locale).to_owned())
}

fn percent(rate: f64) -> String {
    format!("{}%", figure(rate * 100.0))
}

fn headlines<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    view: &BrainOverview,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let figures = [
        ("live", W::LiveFacts, Some(view.live.to_string())),
        (
            "used",
            W::UsedRecently,
            view.used.as_ref().map(ToString::to_string),
        ),
        (
            "awaiting",
            W::AwaitingReview,
            Some(view.awaiting.to_string()),
        ),
        (
            "disputed",
            W::StatusDisputed,
            Some(view.disputed.to_string()),
        ),
    ];
    figures
        .into_iter()
        .fold(
            CardGrid::<S>::new(
                format!("{OVERVIEW_KEY}-figures"),
                W::TabOverview.text(locale),
                room(t, page, size),
                FIGURE_MIN,
            )
            .locale(locale)
            .size_class(size),
            |grid, (key, title, value)| {
                grid.card(GridCard {
                    id: key.to_owned(),
                    label: title.text(locale).to_owned(),
                    body: Card::new(format!("figure-{key}"))
                        .title(title.text(locale), None)
                        .figure(measured(value, locale))
                        .build(t),
                })
            },
        )
        .build(t, &DragState::default())
}

fn kind_row(kind: &KindHealth, locale: Locale) -> Vec<String> {
    let usage = if kind.never_recalled {
        W::NeverRecalled.text(locale).to_owned()
    } else {
        W::NotMeasured.text(locale).to_owned()
    };
    vec![
        kind.kind.clone(),
        kind.facts.to_string(),
        measured(kind.recalled.as_ref().map(ToString::to_string), locale),
        measured(kind.cited.map(percent), locale),
        measured(kind.corrected.map(percent), locale),
        kind.review_due.to_string(),
        usage,
    ]
}

fn table<S: 'static>(
    t: &Tokens,
    view: &BrainOverview,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let column =
        |key: &str, words: W, numeric: bool| TableColumn::new(key, words.text(locale), numeric);
    let grid = DataTable::new(format!("{OVERVIEW_KEY}-kinds"), W::KindTable.text(locale))
        .columns(vec![
            column("kind", W::ColKind, false),
            column("facts", W::Facts, true),
            column("recalled", W::ColRecalled, true),
            column("cited", W::ColCited, true),
            column("corrected", W::ColCorrected, true),
            column("due", W::ReviewDue, true),
            column("use", W::ColUse, false),
        ])
        .rows(view.kinds.iter().map(|k| kind_row(k, locale)).collect())
        .empty(W::OverviewEmpty.text(locale))
        .build(t);
    let picks = row()
        .key(format!("{OVERVIEW_KEY}-open"))
        .role("group")
        .label(W::CmdOpenKind.text(locale))
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(view.kinds.iter().map(|k| {
            let at = RowRef(k.kind.clone());
            Chip::new(format!("open-kind-{}", k.kind), k.kind.clone())
                .size(ChipSize::Md)
                .count(u32::try_from(k.facts).unwrap_or(u32::MAX))
                .size_class(size)
                .on_press(move |state: &mut S| send(state, BrainIntent::OpenKind(at.clone())))
                .build(t)
        }));
    col()
        .key(format!("{OVERVIEW_KEY}-table"))
        .w_full()
        .gap(t.layout.space.sm)
        .child(grid)
        .child(picks)
}
pub(super) fn overview<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    if let Some(state) = fact_state(t, page, size, send) {
        return vec![state];
    }
    vec![
        headlines::<S>(t, page, &page.overview, size),
        table(t, &page.overview, (size, locale), send),
    ]
}
