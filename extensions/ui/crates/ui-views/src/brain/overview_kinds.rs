//! The Overview tab's kind table: each kind's facts, recalls, citation and
//! correction rates and reviews due.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::{BrainOverview, BrainPage, Place};
use super::overview::OVERVIEW_KEY;
use super::strings::{BrainWords as W, MoreWords as M, number, percent};

const NOT_MEASURED: &str = "–";

fn rate(value: Option<f64>, locale: Locale) -> String {
    value.map_or_else(|| NOT_MEASURED.to_owned(), |r| percent(locale, r))
}

const KIND_WEIGHT: f32 = 2.0;
const FIGURE_WEIGHT: f32 = 1.0;

fn cell(t: &Tokens, key: String, weight: f32, numeric: bool) -> El {
    let s = &t.layout.space;
    let cell = col()
        .key(key)
        .grow(weight)
        .min_w(s.none)
        .min_h(t.density.desktop.row)
        .px(s.sm)
        .py(s.xxs)
        .justify_center();
    if numeric { cell.items_end() } else { cell }
}

pub(super) fn kind_table(
    t: &Tokens,
    page: &BrainPage,
    view: &BrainOverview,
    (size, locale): (SizeClass, Locale),
) -> El {
    let narrow = page.place == Place::Pane || size.is_compact();
    let mut heads = vec![
        (W::ColKind.text(locale), false),
        (M::ColFacts.text(locale), true),
        (W::ColRecalled.text(locale), true),
    ];
    if !narrow {
        heads.push((W::ColCited.text(locale), true));
        heads.push((W::ColCorrected.text(locale), true));
    }
    heads.push((W::ReviewDue.text(locale), true));
    let header = kind_header(t, &heads, size);
    let rows = kind_rows(t, view, narrow, (size, locale));
    let mut table = col()
        .key(format!("{OVERVIEW_KEY}-kinds"))
        .role("table")
        .label(W::KindTable.text(locale))
        .w_full()
        .child(header)
        .children(rows);
    if view.kinds.is_empty() {
        table = table.child(
            Empty::new(
                format!("{OVERVIEW_KEY}-kinds-empty"),
                W::OverviewEmpty.text(locale),
                "",
            )
            .build(t, size),
        );
    }
    table
}

fn kind_header(t: &Tokens, heads: &[(&str, bool)], size: SizeClass) -> El {
    let c = &t.kit.c;
    let none = t.layout.space.none;
    let weight = |i: usize| if i == 0 { KIND_WEIGHT } else { FIGURE_WEIGHT };
    row()
        .key(format!("{OVERVIEW_KEY}-kinds-header"))
        .role("row")
        .w_full()
        .border_sides([none, none, t.layout.edge, none], c.border_base)
        .children(heads.iter().enumerate().map(|(i, (words, numeric))| {
            cell(
                t,
                format!("{OVERVIEW_KEY}-kinds-head-{i}"),
                weight(i),
                *numeric,
            )
            .role("columnheader")
            .label((*words).to_owned())
            .child(typography::meta(t, size, *words).wrap().a11y_hidden())
        }))
}

fn kind_rows(
    t: &Tokens,
    view: &BrainOverview,
    narrow: bool,
    (size, locale): (SizeClass, Locale),
) -> Vec<El> {
    let c = &t.kit.c;
    let none = t.layout.space.none;
    view.kinds
        .iter()
        .enumerate()
        .map(|(r, kind)| {
            let mut name = col().child(typography::body(t, size, kind.name.clone()).truncate());
            if narrow {
                let rates = M::KindRates.say(
                    locale,
                    &[
                        ("cited", &rate(kind.cited, locale)),
                        ("corrected", &rate(kind.corrected, locale)),
                    ],
                );
                name = name.child(typography::meta(t, size, rates).wrap());
            }
            let mut figures = vec![number(locale, kind.facts), number(locale, kind.recalled)];
            if !narrow {
                figures.push(rate(kind.cited, locale));
                figures.push(rate(kind.corrected, locale));
            }
            figures.push(number(locale, kind.review_due));
            row()
                .key(format!("{OVERVIEW_KEY}-kinds-row-{r}"))
                .role("row")
                .w_full()
                .border_sides([none, none, t.layout.edge, none], c.border_muted)
                .child(
                    cell(
                        t,
                        format!("{OVERVIEW_KEY}-kinds-cell-{r}-0"),
                        KIND_WEIGHT,
                        false,
                    )
                    .role("cell")
                    .child(name),
                )
                .children(figures.into_iter().enumerate().map(|(i, value)| {
                    cell(
                        t,
                        format!("{OVERVIEW_KEY}-kinds-cell-{r}-{}", i + 1),
                        FIGURE_WEIGHT,
                        true,
                    )
                    .role("cell")
                    .label(value.clone())
                    .child(typography::body(t, size, value).a11y_hidden())
                }))
        })
        .collect()
}
