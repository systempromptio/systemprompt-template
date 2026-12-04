//! The Overview tab: headline figures, kinds never recalled and the health of
//! each kind.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::{BrainOverview, BrainPage, KindHealth, Place};
use super::page::{act, intro, read_state, tiles};
use super::reads::{grid_rows, per_row};
use super::strings::{BrainWords as W, MoreWords as M, number, percent};
use super::{BrainIntent, Dispatch};
use crate::transcript::RowRef;

pub(super) const OVERVIEW_KEY: &str = "brain-overview";
const FIGURES: usize = 4;
const NOT_MEASURED: &str = "–";
const LOADING_ROWS: usize = 4;

fn headlines(t: &Tokens, page: &BrainPage, view: &BrainOverview, size: SizeClass) -> El {
    let locale = page.locale;
    let figures = [
        ("live", W::LiveFacts.text(locale), view.live),
        ("recalled", M::RecalledRecently.text(locale), view.recalled),
        ("awaiting", W::AwaitingReview.text(locale), view.awaiting),
        ("disputed", M::Disputed.text(locale), view.disputed),
    ];
    let cells = figures
        .into_iter()
        .map(|(key, title, value)| {
            Card::new(format!("figure-{key}"))
                .title(title, None)
                .figure(number(locale, value))
                .build(t)
                .h_full()
        })
        .collect();
    grid_rows(
        t,
        (
            &format!("{OVERVIEW_KEY}-figures"),
            W::TabOverview.text(locale),
        ),
        cells,
        per_row(page, size, FIGURES),
    )
}

fn rate(value: Option<f64>, locale: Locale) -> String {
    value.map_or_else(|| NOT_MEASURED.to_owned(), |r| percent(locale, r))
}


fn never<S: 'static>(
    t: &Tokens,
    kind: &KindHealth,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let open = act(
        t,
        (
            &format!("never-open-{}", kind.kind),
            M::OpenItsFacts.text(locale),
        ),
        ButtonKind::Secondary,
        size,
        (send, BrainIntent::OpenKind(RowRef(kind.kind.clone()))),
    );
    Callout::new(
        format!("never-{}", kind.kind),
        CalloutTone::Warning,
        M::NeverRecalledTitle.say(locale, &[("kind", &kind.name)]),
        M::NeverRecalledWhy.text(locale),
    )
    .next_step(M::NeverRecalledNext.text(locale))
    .size_class(size)
    .build(t)
    .child(row().key("never-action").child(open))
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

fn kind_table(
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

fn table<S: 'static>(
    t: &Tokens,
    (page, view): (&BrainPage, &BrainOverview),
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let grid = kind_table(t, page, view, (size, locale));
    let picks = row()
        .key(format!("{OVERVIEW_KEY}-open"))
        .role("group")
        .label(W::CmdOpenKind.text(locale))
        .gap(t.layout.space.xs)
        .flex_wrap()
        .center_y()
        .child(typography::meta(t, size, M::OpenKindFacts.text(locale)).key("open-kind-label"))
        .children(view.kinds.iter().map(|k| {
            let at = RowRef(k.kind.clone());
            Chip::new(format!("open-kind-{}", k.kind), k.name.clone())
                .size(ChipSize::Sm)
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
    let mut out = vec![intro(
        t,
        "overview-intro",
        M::OverviewIntro.text(locale),
        size,
    )];
    if matches!(page.overview, Load::Idle | Load::Loading) {
        out.push(tiles(
            t,
            page,
            ("figure-loading", FIGURES, 2, FIGURES),
            size,
        ));
    }
    if let Some(state) = read_state(
        t,
        OVERVIEW_KEY,
        &page.overview,
        (size, locale),
        (LOADING_ROWS, send),
    ) {
        out.push(state);
        return out;
    }
    let Load::Ready(view) = &page.overview else {
        return out;
    };
    if view.live == 0 && view.kinds.iter().all(|k| k.facts == 0) {
        let add = act(
            t,
            ("overview-add", W::AddFact.text(locale)),
            ButtonKind::Secondary,
            size,
            (send, BrainIntent::AddFact),
        );
        out.push(
            Empty::new(
                "overview-empty",
                M::OverviewEmptyTitle.text(locale),
                W::Empty.text(locale),
            )
            .action(add)
            .build(t, size),
        );
        return out;
    }
    out.push(headlines(t, page, view, size));
    out.extend(
        view.never_recalled()
            .into_iter()
            .map(|k| never(t, k, (size, locale), send)),
    );
    out.push(table(t, (page, view), (size, locale), send));
    out
}
