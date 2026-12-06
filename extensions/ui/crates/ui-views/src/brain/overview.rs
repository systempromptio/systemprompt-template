//! The Overview tab: headline figures, kinds never recalled and the health of
//! each kind.

use systemprompt_screens::brain::Load;
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::layout::SectionHeader;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::{BrainOverview, BrainPage, KindHealth, Place};
use super::overview_kinds::kind_table;
use super::page::{act, intro, read_state, tiles};
use super::reads::{grid_rows, per_row};
use super::strings::{BrainWords as W, MoreWords as M, number};
use super::{BrainIntent, Dispatch};
use crate::transcript::RowRef;

pub(super) const OVERVIEW_KEY: &str = "brain-overview";
const FIGURES: usize = 4;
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
        out.push(empty(t, (size, locale), send));
        return out;
    }
    out.push(headlines(t, page, view, size));
    out.extend(by_kind(t, (page, view), (size, locale), send));
    out
}

fn empty<S: 'static>(t: &Tokens, (size, locale): (SizeClass, Locale), send: Dispatch<S>) -> El {
    let add = act(
        t,
        ("overview-add", W::AddFact.text(locale)),
        ButtonKind::Secondary,
        size,
        (send, BrainIntent::AddFact),
    );
    Empty::new(
        "overview-empty",
        M::OverviewEmptyTitle.text(locale),
        W::Empty.text(locale),
    )
    .action(add)
    .build(t, size)
}

fn by_kind<S: 'static>(
    t: &Tokens,
    (page, view): (&BrainPage, &BrainOverview),
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> Vec<El> {
    let mut out = Vec::with_capacity(2);
    let mut sorted = view.clone();
    sorted
        .kinds
        .sort_by(|a, b| b.facts.cmp(&a.facts).then_with(|| a.name.cmp(&b.name)));
    let s = &t.layout.space;
    let kinds = col()
        .key(format!("{OVERVIEW_KEY}-by-facts"))
        .w_full()
        .gap(s.sm)
        .child(SectionHeader::new("overview-kinds-head", M::KindsByFacts.text(locale)).build(t))
        .child(table(t, (page, &sorted), (size, locale), send));
    let unused = sorted.never_recalled();
    let quiet = (!unused.is_empty()).then(|| {
        col()
            .key(format!("{OVERVIEW_KEY}-never"))
            .w_full()
            .gap(s.sm)
            .child(
                SectionHeader::new("overview-never-head", M::NeverRecalledHead.text(locale))
                    .count(unused.len())
                    .build(t),
            )
            .children(
                unused
                    .into_iter()
                    .map(|k| never(t, k, (size, locale), send)),
            )
    });
    let wide = size == SizeClass::Wide && page.place == Place::Centre;
    match quiet {
        Some(quiet) if wide => out.push(
            row()
                .key(format!("{OVERVIEW_KEY}-columns"))
                .w_full()
                .gap(s.lg)
                .items_start()
                .child(col().grow(2.0).min_w(s.none).child(kinds))
                .child(col().grow(1.0).min_w(s.none).child(quiet)),
        ),
        Some(quiet) => {
            out.push(kinds);
            out.push(quiet);
        },
        None => out.push(kinds),
    }
    out
}
