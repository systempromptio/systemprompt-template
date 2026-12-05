//! The Drive page in the main area: its heading and path, the search and
//! sort, the tree in whichever state the read is in, the sync line and the
//! sync folder.
//! Offline, the connection strip leads the page. At Wide the open document
//! stands beside the tree in the frame's inspector pane.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_components::typography;

use super::crumbs::crumbs;
use super::model::{DrivePage, DriveRead};
use super::row::{frame, height};
use super::states::{StateWords, button, denied, failed, more, offline, placeholder_rows};
use super::strings::DriveWords as W;
use super::sync::{SyncAct, Tray, folder_line, sync_line};
use super::tree::{toolbar, tree};
use super::{DriveHost, DriveIntent, strings};
use crate::governance::muted_line;

pub const DRIVE_KEY: &str = "drive";

// Why: the placeholder rows a loading Drive shows: about a window of the
// densest list, so the page reads as a list arriving.
const SKELETON_ROWS: usize = 8;

// Why: a list is wider than prose but still a column: at 960 pt a row's
// name, chip, time and mark sit within one sweep of the eye.
const MAX_WIDTH: f32 = 960.0;

pub fn drive_page<S: 'static>(
    t: &'static Tokens,
    page: &DrivePage,
    search: &TextEdit,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let s = &t.layout.space;
    let gutter = if size.is_compact() { s.md } else { s.lg };
    let send = host.send;
    let mut column = col()
        .key("drive-column")
        .w_full()
        .max_w(MAX_WIDTH)
        .h_full()
        .min_h(s.none)
        .px(gutter)
        .pt(s.md)
        .gap(s.sm)
        .child(
            typography::section_title(t, size, W::Drive.text(locale))
                .key("drive-title")
                .level(1),
        )
        .child(crumbs(
            t,
            &page.path,
            (size, locale),
            move |s: &mut S, id| {
                send(s, DriveIntent::OpenCrumb(id));
            },
        ));
    if let Some(why) = strings::not_admitted(locale, page.admission) {
        return region(t, locale).child(column.child(muted_line(
            t,
            "drive-not-admitted",
            why,
            size,
        )));
    }
    let content = matches!(page.read, DriveRead::Ready | DriveRead::Offline { .. });
    // Why: the search and sort stand while the list loads, so the first row
    // lands where the first placeholder stood.
    if content || page.read == DriveRead::Loading {
        column = column.child(toolbar(t, page, search, host, size));
    }
    column = column.child(body(t, page, host, size));
    if content {
        column = column.children(footer(t, page, send, size));
    }
    let mut region = region(t, locale);
    if let DriveRead::Offline { saved } = &page.read {
        let words = saved.as_deref().map_or_else(
            || W::Offline.text(locale).to_owned(),
            |when| strings::saved(locale, when),
        );
        region = region.child(offline(
            t,
            "drive-offline",
            W::OfflineTitle.text(locale),
            &words,
            size,
        ));
    }
    region.child(column)
}

// Why: under the tree once it has rows: Load more while the instance holds
// more and the sync's line; the sync folder's line stands even with none.
fn footer<S: 'static>(
    t: &Tokens,
    page: &DrivePage,
    send: super::Dispatch<S>,
    size: SizeClass,
) -> Vec<El> {
    let locale = page.locale;
    let mut out = Vec::new();
    if !page.entries.is_empty() {
        if page.more {
            let load = act(
                t,
                ("drive-more", W::LoadMore.text(locale)),
                ButtonKind::Secondary,
                size,
                move |s: &mut S| {
                    send(s, DriveIntent::LoadMore);
                },
            );
            out.push(more(t, "drive-partial", W::LoadingMore.text(locale), load));
        }
        let tray = Tray {
            paused: matches!(page.read, DriveRead::Offline { .. }),
            open: page.issues_open,
            locale,
        };
        out.push(sync_line(t, &page.sync, tray, size, to_intent(send)));
    }
    out.push(folder_line(
        t,
        &page.folder,
        (size, locale),
        to_intent(send),
    ));
    out
}

// Why: the sync line's presses are the page's own intents.
fn to_intent<S: 'static>(send: super::Dispatch<S>) -> impl Fn(&mut S, SyncAct) + Copy + 'static {
    move |s, act| send(s, act.into())
}

fn region(t: &Tokens, locale: Locale) -> El {
    col()
        .key(DRIVE_KEY)
        .role("region")
        .label(W::Drive.text(locale))
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .items_center()
        .pb(t.layout.space.sm)
}

fn act<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    kind: ButtonKind,
    size: SizeClass,
    press: impl Fn(&mut S) + 'static,
) -> El {
    button(
        t,
        &ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind),
        size,
        press,
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn body<S: 'static>(
    t: &'static Tokens,
    page: &DrivePage,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let send = host.send;
    let locale = page.locale;
    let words = |key, title, cause, next| StateWords {
        key,
        title,
        cause,
        next,
    };
    match &page.read {
        DriveRead::Loading => placeholder_rows(
            t,
            "drive-loading",
            W::Loading.text(locale),
            SKELETON_ROWS,
            |i| frame(t, format!("drive-loading-row-{i}"), 0, size).min_h(height(t, size)),
        ),
        DriveRead::Failed { cause } => {
            let retry = act(
                t,
                ("drive-retry", W::Retry.text(locale)),
                ButtonKind::Secondary,
                size,
                move |s: &mut S| {
                    send(s, DriveIntent::RetryLoad);
                },
            );
            failed(
                t,
                &words(
                    "drive-failed",
                    W::Unavailable.text(locale),
                    cause,
                    W::NextLoad.text(locale),
                ),
                size,
                retry,
            )
        },
        DriveRead::Denied { rule } => {
            let ask = page.ask.then(|| {
                act(
                    t,
                    ("drive-ask", W::AskAccess.text(locale)),
                    ButtonKind::Secondary,
                    size,
                    move |s: &mut S| {
                        send(s, DriveIntent::AskForAccess);
                    },
                )
            });
            let cause = strings::denied(locale, rule.as_deref());
            denied(
                t,
                &words(
                    "drive-denied",
                    W::DeniedTitle.text(locale),
                    &cause,
                    W::NextDenied.text(locale),
                ),
                size,
                ask,
            )
        },
        DriveRead::Ready | DriveRead::Offline { .. } if page.entries.is_empty() => {
            let words = if page.searching {
                W::NoMatches.text(locale)
            } else if matches!(page.read, DriveRead::Offline { .. }) {
                W::OfflineEmpty.text(locale)
            } else {
                W::Empty.text(locale)
            };
            muted_line(t, "drive-empty", words, size)
        },
        DriveRead::Ready | DriveRead::Offline { .. } => tree(t, page, host, size),
    }
}
