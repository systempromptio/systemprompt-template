//! The Overview tab: headline figures, kinds never recalled and the health of
//! each kind.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::card_grid::{CardGrid, GridCard};
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::table::{DataTable, TableColumn};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::cards::room;
use super::model::{BrainOverview, BrainPage, KindHealth};
use super::page::{act, intro, read_state};
use super::strings::{BrainWords as W, MoreWords as M, number, percent};
use super::{BrainIntent, Dispatch};
use crate::transcript::RowRef;

pub(super) const OVERVIEW_KEY: &str = "brain-overview";
const FIGURE_MIN: f32 = 180.0;
const LOADING_ROWS: usize = 4;

fn headlines<S: 'static>(
    t: &Tokens,
    page: &BrainPage,
    view: &BrainOverview,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let figures = [
        ("live", W::LiveFacts.text(locale), view.live),
        ("recalled", M::RecalledRecently.text(locale), view.recalled),
        ("awaiting", W::AwaitingReview.text(locale), view.awaiting),
        ("disputed", M::Disputed.text(locale), view.disputed),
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
                    label: title.to_owned(),
                    body: Card::new(format!("figure-{key}"))
                        .title(title, None)
                        .figure(number(locale, value))
                        .build(t),
                })
            },
        )
        .build(t, &DragState::default())
}

fn rate(value: Option<f64>, locale: Locale) -> String {
    value.map_or_else(
        || W::NotMeasured.text(locale).to_owned(),
        |r| percent(locale, r),
    )
}

fn kind_row(kind: &KindHealth, locale: Locale) -> Vec<String> {
    let usage = if kind.never_recalled() {
        W::NeverRecalled.text(locale)
    } else {
        M::InUse.text(locale)
    };
    vec![
        kind.name.clone(),
        number(locale, kind.facts),
        number(locale, kind.recalled),
        rate(kind.cited, locale),
        rate(kind.corrected, locale),
        number(locale, kind.review_due),
        usage.to_owned(),
    ]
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

fn table<S: 'static>(
    t: &Tokens,
    view: &BrainOverview,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let column = |key: &str, words: &str, numeric: bool| TableColumn::new(key, words, numeric);
    let grid = DataTable::new(format!("{OVERVIEW_KEY}-kinds"), W::KindTable.text(locale))
        .columns(vec![
            column("kind", W::ColKind.text(locale), false),
            column("facts", M::ColFacts.text(locale), true),
            column("recalled", W::ColRecalled.text(locale), true),
            column("cited", W::ColCited.text(locale), true),
            column("corrected", W::ColCorrected.text(locale), true),
            column("due", W::ReviewDue.text(locale), true),
            column("use", W::ColUse.text(locale), false),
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
            Chip::new(format!("open-kind-{}", k.kind), k.name.clone())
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
    let mut out = vec![intro(
        t,
        "overview-intro",
        M::OverviewIntro.text(locale),
        size,
    )];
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
    out.push(headlines::<S>(t, page, view, size));
    out.extend(
        view.never_recalled()
            .into_iter()
            .map(|k| never(t, k, (size, locale), send)),
    );
    out.push(table(t, view, (size, locale), send));
    out
}
