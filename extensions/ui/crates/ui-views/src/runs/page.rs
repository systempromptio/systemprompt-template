//! The frame every run page shares: a heading, then by where the read
//! stands skeleton rows, the failure with Try again, or the content under
//! the stale line when it is kept after a failed refresh. Empty is the
//! page's one muted line.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::strings::{RunWords as W, word};
use crate::governance::{
    Failure, PageLoad, failed_in, muted_line, skeleton_rows_in, stale_line_in, touch_height,
    two_line_height,
};

// Why: the placeholder count fills a phone's first screen of rows.
const SKELETON_ROWS: usize = 5;

pub(super) struct PageWords<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub failed: &'a str,
    pub empty: &'a str,
    pub locale: Locale,
}

impl PageWords<'static> {
    // Why: a page's heading, failure title and empty line, read from the
    // catalogue in the page's language.
    pub(super) fn of(key: &'static str, (title, failed, empty): (W, W, W), locale: Locale) -> Self {
        Self {
            key,
            title: word(locale, title),
            failed: word(locale, failed),
            empty: word(locale, empty),
            locale,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    pub kind: ButtonKind,
    pub disabled: bool,
    pub busy: bool,
}

impl Look {
    pub(super) const fn of(kind: ButtonKind) -> Self {
        Self {
            kind,
            disabled: false,
            busy: false,
        }
    }
}

pub(super) fn button<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    look: Look,
    size: SizeClass,
    press: impl Fn(&mut S) + 'static,
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(look.kind)
        .size(ButtonSize::Small)
        .disabled(look.disabled || look.busy)
        .busy(look.busy)
        .view(t, press)
        .min_h(touch_height(t, size))
}

fn header(t: &Tokens, words: &PageWords<'_>, size: SizeClass, trailing: Option<El>) -> El {
    row()
        .key(format!("{}-header", words.key))
        .w_full()
        .min_h(touch_height(t, size))
        .center_y()
        .gap(t.layout.space.sm)
        .child(
            typography::section_title(t, size, words.title.to_owned())
                .key(format!("{}-heading", words.key))
                .role("heading")
                .label(words.title.to_owned())
                .level(1)
                .focusable(true)
                .grow(1.0),
        )
        .children(trailing)
}

/// What a page holds under its heading: what sits at the heading's end,
/// what Try again does, and the rows once loaded.
pub(super) struct PageBody<S> {
    pub trailing: Option<El>,
    pub retry: fn(&mut S),
    pub rows: Vec<El>,
}

pub(super) fn page<S: 'static>(
    t: &Tokens,
    words: &PageWords<'_>,
    load: &PageLoad,
    size: SizeClass,
    held: PageBody<S>,
) -> El {
    let PageBody {
        trailing,
        retry,
        rows,
    } = held;
    let s = &t.layout.space;
    let l = words.locale;
    let retry_key = format!("{}-retry", words.key);
    let content: Vec<El> = match load {
        PageLoad::Loading => vec![skeleton_rows_in(
            t,
            &format!("{}-loading", words.key),
            (SKELETON_ROWS, two_line_height(t, size)),
            t.kit.c.layer_01,
            l,
        )],
        PageLoad::Failed { cause } => vec![failed_in(
            t,
            &Failure {
                key: &format!("{}-failed", words.key),
                title: words.failed,
                cause,
            },
            size,
            button(
                t,
                (&retry_key, word(l, W::Retry)),
                Look::of(ButtonKind::Secondary),
                size,
                retry,
            ),
            l,
        )],
        PageLoad::Stale { since, cause } => {
            let mut out = vec![stale_line_in(
                t,
                &format!("{}-stale", words.key),
                (*since, cause),
                size,
                l,
            )];
            out.extend(rows_or_empty(t, words, size, rows));
            out
        },
        PageLoad::Refused(_) | PageLoad::Empty | PageLoad::Offline | PageLoad::Ready => {
            rows_or_empty(t, words, size, rows)
        },
    };
    let body = col()
        .key(format!("{}-body", words.key))
        .role("region")
        .label(words.title.to_owned())
        .w_full()
        .gap(s.md)
        .child(header(t, words, size, trailing))
        .children(content);
    col()
        .key(words.key.to_owned())
        .w_full()
        .h_full()
        .py(s.lg)
        .fill(t.kit.c.layer_01)
        .child(crate::look::column(&format!("{}-column", words.key), body))
}

fn rows_or_empty(t: &Tokens, words: &PageWords<'_>, size: SizeClass, rows: Vec<El>) -> Vec<El> {
    if rows.is_empty() {
        return vec![muted_line(
            t,
            &format!("{}-empty", words.key),
            words.empty,
            size,
        )];
    }
    rows
}

pub(super) fn two_line(t: &Tokens, key: &str, title: String, meta: String, size: SizeClass) -> El {
    let s = &t.layout.space;
    row()
        .key(key.to_owned())
        .w_full()
        .min_h(two_line_height(t, size))
        .px(s.sm)
        .gap(s.sm)
        .center_y()
        .radius(t.kit.radius.md)
        .child(
            col()
                .key(format!("{key}-copy"))
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .gap(s.xxs)
                .child(
                    typography::body_strong(t, size, title)
                        .key(format!("{key}-title"))
                        .truncate()
                        .a11y_hidden(),
                )
                .child(
                    typography::meta(t, size, meta)
                        .key(format!("{key}-meta"))
                        .wrap()
                        .a11y_hidden(),
                ),
        )
}
