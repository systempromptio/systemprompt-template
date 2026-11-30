//! The Drive page in the main area: its heading and path, the search and
//! sort, the tree in whichever state the read is in, and the sync line.
//! Offline, the connection strip leads the page. At Wide the open document
//! stands beside the tree in the frame's inspector pane.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;

use super::crumbs::{ROOT_ID, crumbs};
use super::model::{DrivePage, DriveRead};
use super::row::{frame, height};
use super::states::{StateWords, button, denied, empty, failed, more, offline, placeholder_rows};
use super::sync::{Tray, sync_line};
use super::tree::{toolbar, tree};
use super::{DriveHost, DriveIntent, strings};
use crate::transcript::RowRef;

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
            typography::page_title(t, size, strings::DRIVE)
                .key("drive-title")
                .level(1),
        )
        .child(crumbs(t, &page.path, size, send));
    let content = matches!(page.read, DriveRead::Ready | DriveRead::Offline { .. });
    // Why: the search and sort stand while the list loads, so the first row
    // lands where the first placeholder stood.
    if content || page.read == DriveRead::Loading {
        column = column.child(toolbar(t, page, search, host, size));
    }
    column = column.child(body(t, page, host, size));
    if content && !page.entries.is_empty() {
        if page.more {
            let load = act(
                t,
                ("drive-more", strings::LOAD_MORE),
                ButtonKind::Secondary,
                size,
                move |s: &mut S| {
                    send(s, DriveIntent::LoadMore);
                },
            );
            column = column.child(more(t, "drive-partial", strings::LOADING_MORE, load));
        }
        let tray = Tray {
            paused: matches!(page.read, DriveRead::Offline { .. }),
            open: page.issues_open,
        };
        column = column.child(sync_line(t, &page.sync, tray, size, send));
    }
    let mut region = col()
        .key(DRIVE_KEY)
        .role("region")
        .label(strings::DRIVE)
        .w_full()
        .h_full()
        .min_h(s.none)
        .items_center()
        .pb(s.sm);
    if let DriveRead::Offline { saved } = &page.read {
        let words = saved
            .as_deref()
            .map_or_else(|| strings::OFFLINE.to_owned(), strings::saved);
        region = region.child(offline(
            t,
            "drive-offline",
            strings::OFFLINE_TITLE,
            &words,
            size,
        ));
    }
    region.child(column)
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
        ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind),
        size,
        press,
    )
}

fn body<S: 'static>(
    t: &'static Tokens,
    page: &DrivePage,
    host: DriveHost<S>,
    size: SizeClass,
) -> El {
    let send = host.send;
    let words = |key, title, cause, next| StateWords {
        key,
        title,
        cause,
        next,
    };
    match &page.read {
        DriveRead::Loading => {
            placeholder_rows(t, "drive-loading", strings::LOADING, SKELETON_ROWS, |i| {
                frame(t, format!("drive-loading-row-{i}"), 0, size).min_h(height(t, size))
            })
        },
        DriveRead::Failed { cause } => {
            let retry = act(
                t,
                ("drive-retry", strings::RETRY),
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
                    strings::UNAVAILABLE,
                    cause,
                    strings::NEXT_LOAD,
                ),
                size,
                retry,
            )
        },
        DriveRead::Denied { rule } => {
            let ask = act(
                t,
                ("drive-ask", strings::ASK_ACCESS),
                ButtonKind::Secondary,
                size,
                move |s: &mut S| {
                    send(s, DriveIntent::AskForAccess);
                },
            );
            let cause = strings::denied(rule.as_deref());
            denied(
                t,
                &words(
                    "drive-denied",
                    strings::DENIED_TITLE,
                    &cause,
                    strings::NEXT_DENIED,
                ),
                size,
                ask,
            )
        },
        DriveRead::Ready | DriveRead::Offline { .. } if page.entries.is_empty() => {
            if page.searching {
                let clear = act(
                    t,
                    ("drive-clear", strings::CLEAR_SEARCH),
                    ButtonKind::Secondary,
                    size,
                    move |s: &mut S| {
                        send(s, DriveIntent::ClearSearch);
                    },
                );
                let said = words(
                    "drive-empty",
                    strings::NO_MATCHES_TITLE,
                    strings::NO_MATCHES_BODY,
                    "",
                );
                empty(t, &said, &glyphs::SEARCH, Some(clear))
            } else if matches!(page.read, DriveRead::Offline { .. }) {
                // Why: offline there is nothing to create a document in, so
                // the state says what returns and offers nothing.
                let said = words(
                    "drive-empty",
                    strings::OFFLINE_EMPTY_TITLE,
                    strings::OFFLINE_EMPTY_BODY,
                    "",
                );
                empty(t, &said, &glyphs::FOLDER, None)
            } else {
                let root = RowRef(ROOT_ID.to_owned());
                let open = act(
                    t,
                    ("drive-open-browser", strings::OPEN_IN_BROWSER),
                    ButtonKind::Primary,
                    size,
                    move |s: &mut S| {
                        send(s, DriveIntent::OpenInBrowser(root.clone()));
                    },
                );
                let said = words("drive-empty", strings::EMPTY_TITLE, strings::EMPTY_BODY, "");
                empty(t, &said, &glyphs::FOLDER_OPEN, Some(open))
            }
        },
        DriveRead::Ready | DriveRead::Offline { .. } => tree(t, page, host, size),
    }
}
