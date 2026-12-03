//! The Drive browser in the main area: the head, what the last change told,
//! the uploads in flight, the bulk bar or the move picker, the documents as a
//! list or a grid in whichever state the read is in, and the sync under them.
//! Offline, the connection strip leads.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::super::model::DriveRead;
use super::super::states::{StateWords, button, denied, failed, offline, placeholder_rows};
use super::super::strings::DriveWords;
use super::super::touch_target;
use super::edits::{bulk, mover, rename};
use super::footer::footer;
use super::items::{grid, list_row};
use super::model::{BrowserLayout, BrowserPage, BrowserScope};
use super::model_edits::Editing;
use super::notice::notice;
use super::strings::BrowserWords as W;
use super::uploads::uploads;
use super::{BrowserHost, BrowserInput, BrowserIntent};

pub const BROWSER_KEY: &str = "drive-browser";

// Why: about a window of the densest list, so loading reads as rows arriving.
const SKELETON_ROWS: usize = 8;

pub fn drive_browser<S: 'static>(
    t: &'static Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    let s = &t.layout.space;
    let gutter = gutter(t, size);
    let mut region = col()
        .key(BROWSER_KEY)
        .role("region")
        .label(W::Drive.text(locale))
        .w_full()
        .h_full()
        .min_h(s.none)
        .gap(s.sm)
        .px(gutter)
        .pt(s.md)
        .pb(s.sm);
    if let DriveRead::Offline { saved } = &page.read {
        let words = saved
            .clone()
            .unwrap_or_else(|| W::Offline.text(locale).to_owned());
        region = region.child(offline(
            t,
            "browser-offline",
            W::OfflineTitle.text(locale),
            &words,
            size,
        ));
    }
    region = region.child(
        typography::section_title(t, size, W::Drive.text(locale))
            .key("browser-title")
            .level(1),
    );
    let blocked = matches!(
        page.read,
        DriveRead::Failed { .. } | DriveRead::Denied { .. }
    );
    if !blocked {
        region = region.child(super::toolbar::head(t, (page, input), host, size, layer));
        region = region.children(notice(t, page, size, host.send));
        region = region.children(uploads(t, &page.uploads, (size, locale), host.send));
        if let Editing::Move { folders, .. } = &page.editing {
            region = region.child(mover(t, page, folders, size, host.send));
        }
        region = region.children(bulk(t, page, size, host.send));
    }
    region = region.child(body(t, (page, input), host, size, layer));
    if matches!(page.read, DriveRead::Ready | DriveRead::Offline { .. }) {
        region = region.children(footer(t, page, host, size));
    }
    region
}

pub(super) const fn gutter(t: &Tokens, size: SizeClass) -> f32 {
    if size.is_compact() {
        t.layout.space.md
    } else {
        t.layout.space.lg
    }
}

fn empty_words(page: &BrowserPage) -> W {
    if page.filtered() {
        return W::NoMatches;
    }
    match page.scope {
        BrowserScope::Mine => W::EmptyMine,
        BrowserScope::Shared => W::EmptyShared,
        BrowserScope::Recent => W::EmptyRecent,
        BrowserScope::Folder { .. } => W::EmptyFolder,
        BrowserScope::Conversation { .. } => W::EmptyChat,
    }
}

fn retry<S: 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    size: SizeClass,
    host: BrowserHost<S>,
    intent: BrowserIntent,
) -> El {
    let send = host.send;
    button(
        t,
        &ButtonProps::new(key.to_owned(), label.to_owned()).kind(ButtonKind::Secondary),
        size,
        move |s: &mut S| send(s, intent.clone()),
    )
}

fn denied_cause(locale: Locale, rule: Option<&str>) -> String {
    rule.map_or_else(
        || W::Denied.text(locale).to_owned(),
        |rule| W::DeniedRule.say(locale, &[("rule", rule)]),
    )
}

fn body<S: 'static>(
    t: &'static Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    match &page.read {
        DriveRead::Loading => placeholder_rows(
            t,
            "browser-loading",
            W::Loading.text(locale),
            SKELETON_ROWS,
            |i| {
                col()
                    .key(format!("browser-loading-row-{i}"))
                    .w_full()
                    .min_h(touch_target(t, size))
                    .px(t.layout.space.sm)
                    .center_y()
            },
        ),
        DriveRead::Failed { cause } => {
            let again = retry(
                t,
                ("browser-retry", W::Retry.text(locale)),
                size,
                host,
                BrowserIntent::Retry,
            );
            let words = StateWords {
                key: "browser-failed",
                title: W::Unavailable.text(locale),
                cause,
                next: W::NextLoad.text(locale),
            };
            failed(t, &words, size, again)
        },
        DriveRead::Denied { rule } => {
            let ask = page.ask.then(|| {
                retry(
                    t,
                    ("browser-ask", W::AskAccess.text(locale)),
                    size,
                    host,
                    BrowserIntent::AskForAccess,
                )
            });
            let cause = denied_cause(locale, rule.as_deref());
            let words = StateWords {
                key: "browser-denied",
                title: W::DeniedTitle.text(locale),
                cause: &cause,
                next: W::NextDenied.text(locale),
            };
            denied(t, &words, size, ask)
        },
        DriveRead::Ready | DriveRead::Offline { .. } if page.items.is_empty() => {
            // Why: a search that finds nothing says so in the Drive's own
            // words, not those of a filter.
            let words = if input.search.text.trim().is_empty() {
                empty_words(page).text(locale)
            } else {
                DriveWords::NoMatches.text(locale)
            };
            EmptyState::new("browser-empty", words).build(t)
        },
        DriveRead::Ready | DriveRead::Offline { .. } => items(t, (page, input), host, size, layer),
    }
}

fn items<S: 'static>(
    t: &'static Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let column = col().key("browser-items").w_full();
    match page.layout {
        BrowserLayout::Grid => column.child(grid(t, (page, input), host, size, layer)),
        BrowserLayout::List => column
            .role("list")
            .label(W::Items.text(page.locale))
            .children(page.items.iter().map(|item| {
                if page.editing == Editing::Rename(item.id.clone()) {
                    rename(t, page, item, (input, host), size)
                } else {
                    list_row(t, (page, item), host, size, layer)
                }
            })),
    }
}
