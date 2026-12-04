//! What every tab draws around a read: its opening line, and its loading,
//! refused and failed states through the page scaffold's helpers.

use systemprompt_screens::brain::{BrainFailure, Load};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::page::failed as page_failed;
use systemprompt_ui_components::page::strings::PageWords;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::{
    RowKind, Skeleton, fill as skeleton_fill, skeleton_row,
};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::page::act;
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainIntent, Dispatch, strings};

pub(super) fn intro(t: &Tokens, key: &str, line: &str, size: SizeClass) -> El {
    typography::body(t, size, line).key(key.to_owned()).wrap()
}

const PILL_SPAN: f32 = 1.5;

fn loading_rows(t: &Tokens, key: &str, rows: usize, locale: Locale) -> El {
    let pill = |i: usize| {
        el().key(format!("{key}-pill-{i}"))
            .w(t.layout.space.xxxl * PILL_SPAN)
            .h(t.layout.space.lg)
            .radius(t.layout.radius_full)
            .fill(skeleton_fill(t))
    };
    col()
        .key(format!("{key}-loading"))
        .label(W::Loading.text(locale))
        .w_full()
        .busy(true)
        .children((0..rows).map(|i| {
            skeleton_row(t, format!("{key}-row-{i}"), RowKind::Tall, None)
                .w_full()
                .child(pill(i))
        }))
}

pub(super) fn read_state<T, S: 'static>(
    t: &Tokens,
    key: &str,
    load: &Load<T>,
    (size, locale): (SizeClass, Locale),
    (rows, send): (usize, Dispatch<S>),
) -> Option<El> {
    match load {
        Load::Idle | Load::Loading => Some(loading_rows(t, key, rows, locale)),
        Load::Failed(BrainFailure::Forbidden) => Some(
            Callout::new(
                format!("{key}-refused"),
                CalloutTone::Warning,
                PageWords::Refused.text(locale),
                M::ReadRefused.text(locale),
            )
            .next_step(PageWords::RefusedNext.text(locale))
            .size_class(size)
            .build(t),
        ),
        Load::Failed(failure) => {
            let retry = act(
                t,
                (&format!("{key}-retry"), W::Retry.text(locale)),
                ButtonKind::Secondary,
                size,
                (send, BrainIntent::RetryLoad),
            );
            Some(page_failed(
                t,
                (
                    &format!("{key}-failed"),
                    W::Unavailable.text(locale),
                    strings::failure(locale, *failure),
                ),
                size,
                retry,
                locale,
            ))
        },
        Load::Ready(_) => None,
    }
}

pub(super) fn per_row(page: &super::model::BrainPage, size: SizeClass, most: usize) -> usize {
    let narrow = page.place == super::model::Place::Pane || size.is_compact();
    match (narrow, size) {
        (true, _) => most.div_ceil(2).clamp(1, 2),
        (false, SizeClass::Wide) => most,
        (false, _) => most.min(2),
    }
}

pub(super) fn grid_rows(t: &Tokens, (key, label): (&str, &str), cells: Vec<El>, per: usize) -> El {
    let s = &t.layout.space;
    let per = per.max(1);
    let mut rows = Vec::new();
    let mut cells = cells.into_iter().peekable();
    while cells.peek().is_some() {
        let mut line = row()
            .key(format!("{key}-row-{}", rows.len()))
            .w_full()
            .gap(s.md);
        for _ in 0..per {
            let slot = col().grow(1.0).min_w(s.none);
            line = line.child(match cells.next() {
                Some(cell) => slot.child(cell),
                None => slot,
            });
        }
        rows.push(line);
    }
    col()
        .key(key.to_owned())
        .role("list")
        .label(label.to_owned())
        .w_full()
        .gap(s.md)
        .children(rows)
}

pub(super) fn tiles(
    t: &Tokens,
    page: &super::model::BrainPage,
    (key, count, lines, most): (&str, usize, usize, usize),
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let cells = (0..count)
        .map(|i| {
            Card::new(format!("{key}-{i}"))
                .child(
                    Skeleton::new(format!("{key}-lines-{i}"), W::Loading.text(locale))
                        .lines(lines)
                        .build(t),
                )
                .build(t)
                .h_full()
        })
        .collect();
    grid_rows(
        t,
        (key, W::Loading.text(locale)),
        cells,
        per_row(page, size, most),
    )
    .busy(true)
}
