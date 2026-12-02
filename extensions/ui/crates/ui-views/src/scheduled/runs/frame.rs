//! The frame the viewer and the panel share: a heading, then by where the
//! read stands skeleton rows, the failure with Try again, the refusal with
//! Ask for access, an offline or stale line over what was last read, or the
//! content; with nothing to show, the page's one muted line.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, LiveRegion, col, row};
use systemprompt_ui_components::typography;

use super::words::RunViewWords as W;
use crate::governance::{
    Failure, PageLoad, failed_in, muted_line, refused_in, skeleton_rows_in, stale_line_in,
    touch_height, two_line_height,
};

// Why: the placeholder count fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 4;

/// A page's key, heading, failure title and empty line.
pub(super) struct RunPage<'a> {
    pub key: &'a str,
    pub title: String,
    pub failed: W,
    pub empty: String,
    pub locale: Locale,
}

/// Where Try again and Ask for access go, and what sits at the heading's end.
pub(super) struct RunPagePresses<S, I> {
    pub send: fn(&mut S, I),
    pub retry: I,
    pub ask: I,
    pub trailing: Option<El>,
}

pub(super) fn press<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, busy): (bool, bool),
    size: SizeClass,
    (send, intent): (fn(&mut S, I), I),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled || busy)
        .busy(busy)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn header(t: &Tokens, page: &RunPage<'_>, size: SizeClass, trailing: Option<El>) -> El {
    row()
        .key(format!("{}-header", page.key))
        .w_full()
        .min_h(touch_height(t, size))
        .center_y()
        .gap(t.layout.space.sm)
        .flex_wrap()
        .child(
            typography::section_title(t, size, page.title.clone())
                .key(format!("{}-heading", page.key))
                .role("heading")
                .label(page.title.clone())
                .level(1)
                .focusable(true)
                .grow(1.0),
        )
        .children(trailing)
}

fn content<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    page: &RunPage<'_>,
    (load, size): (&PageLoad, SizeClass),
    presses: &RunPagePresses<S, I>,
    rows: Vec<El>,
) -> Vec<El> {
    let l = page.locale;
    let key = page.key;
    let button = |name: &str, word: W, intent: I| {
        let key = format!("{key}-{name}");
        press(
            t,
            (&key, word.text(l), ButtonKind::Secondary),
            (false, false),
            size,
            (presses.send, intent),
        )
    };
    let rows = if rows.is_empty() {
        vec![muted_line(t, &format!("{key}-empty"), &page.empty, size)]
    } else {
        rows
    };
    match load {
        PageLoad::Loading => vec![skeleton_rows_in(
            t,
            &format!("{key}-loading"),
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            l,
        )],
        PageLoad::Failed { cause } => {
            let retry = button("retry", W::Retry, presses.retry.clone());
            let failure = Failure {
                key: &format!("{key}-failed"),
                title: page.failed.text(l),
                cause,
            };
            vec![failed_in(t, &failure, size, retry, l)]
        },
        PageLoad::Refused(refusal) => {
            let ask = button("ask", W::AskAccess, presses.ask.clone());
            vec![refused_in(
                t,
                (&format!("{key}-refused"), refusal),
                size,
                ask,
                l,
            )]
        },
        PageLoad::Stale { since, cause } => {
            let mut out = vec![stale_line_in(
                t,
                &format!("{key}-stale"),
                (*since, cause),
                size,
                l,
            )];
            out.extend(rows);
            out
        },
        PageLoad::Offline => {
            let line = InlineNotice::new(format!("{key}-offline"), W::Offline.text(l))
                .size_class(size)
                .build(t)
                .live_region(LiveRegion::Polite);
            let mut out = vec![line];
            out.extend(rows);
            out
        },
        PageLoad::Empty => vec![muted_line(t, &format!("{key}-empty"), &page.empty, size)],
        PageLoad::Ready => rows,
    }
}

pub(super) fn framed<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    page: &RunPage<'_>,
    (load, size): (&PageLoad, SizeClass),
    presses: RunPagePresses<S, I>,
    rows: Vec<El>,
) -> El {
    let s = &t.layout.space;
    let body = content(t, page, (load, size), &presses, rows);
    col()
        .key(page.key.to_owned())
        .role("region")
        .label(page.title.clone())
        .busy(matches!(load, PageLoad::Loading))
        .w_full()
        .gap(s.md)
        .px(s.md)
        .py(s.md)
        .child(header(t, page, size, presses.trailing))
        .children(body)
}
