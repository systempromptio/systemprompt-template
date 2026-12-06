//! The Drive browser on the shared page scaffold: the title with New at its
//! trailing edge, the path and the one toolbar row under it, then what the
//! last change told, the uploads in flight, the move picker or the rename
//! field, the documents as a table or a grid in whichever state the read is
//! in, and the quiet sync strip at the foot. Offline, the connection strip
//! leads the body.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::page::{self, Empty, FORM_MEASURE, Page, Place};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::RowKind;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::super::model::DriveRead;
use super::super::states::{button, offline};
use super::super::strings::DrivePageWords;
use super::edits::{mover, rename};
use super::footer::{footer, more};
use super::items::grid;
use super::menus::new_menu;
use super::model::{BrowserLayout, BrowserPage, BrowserScope};
use super::model_edits::Editing;
use super::notice::notice;
use super::strings::BrowserWords as W;
use super::table::{ITEMS_KEY, table};
use super::uploads::uploads;
use super::{BrowserHost, BrowserInput, BrowserIntent};

pub const BROWSER_KEY: &str = "drive-browser";

// Why: about a window of the densest list, so loading reads as rows arriving.
const SKELETON_ROWS: usize = 8;

// Why: a browser narrower than a form's measure is a side pane's, and takes
// the pane's title step and tight gutter.
fn place_of(page: &BrowserPage, size: SizeClass) -> Place {
    if size.is_compact() || page.width < FORM_MEASURE {
        Place::Pane
    } else {
        Place::Centre
    }
}

pub(super) fn gutter(t: &Tokens, page: &BrowserPage, size: SizeClass) -> f32 {
    page::gutter(t, place_of(page, size), size)
}

pub fn drive_browser<S: 'static>(
    t: &'static Tokens,
    (page, input): (&BrowserPage, &BrowserInput<'_>),
    host: BrowserHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    let blocked = matches!(
        page.read,
        DriveRead::Failed { .. } | DriveRead::Denied { .. }
    );
    let mut sheet = Page::new(BROWSER_KEY, W::Drive.text(locale))
        .place(place_of(page, size))
        .size_class(size)
        .locale(locale);
    if !blocked {
        sheet = sheet
            .action(new_menu(t, page, (size, host.send), layer))
            .toolbar(super::toolbar::head(t, (page, input), host, size, layer));
    }
    if let DriveRead::Offline { saved } = &page.read {
        let words = saved
            .clone()
            .unwrap_or_else(|| W::Offline.text(locale).to_owned());
        sheet = sheet.child(offline(
            t,
            "browser-offline",
            W::OfflineTitle.text(locale),
            &words,
            size,
        ));
    }
    if !blocked {
        sheet = sheet
            .children(notice(t, page, size, host.send))
            .children(uploads(t, &page.uploads, (size, locale), host.send));
        if let Editing::Move { folders, .. } = &page.editing {
            sheet = sheet.child(mover(t, page, folders, size, host.send));
        }
        // Why: the list draws the field in the row; the grid's cards have no
        // name cell, so it stands over them.
        if let (Editing::Rename(id), BrowserLayout::Grid) = (&page.editing, page.layout) {
            let item = page.items.iter().find(|i| &i.id == id);
            sheet = sheet.children(item.map(|item| rename(t, page, item, (input, host), size)));
        }
    }
    sheet = sheet.child(body(t, (page, input), host, size, layer));
    if matches!(page.read, DriveRead::Ready | DriveRead::Offline { .. }) {
        sheet = sheet
            .children(more(t, page, host, size))
            .child(footer(t, page, host, size));
    }
    sheet.build(t)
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
        DriveRead::Loading => page::loading(
            t,
            "browser-loading",
            (RowKind::Title, SKELETON_ROWS),
            locale,
        ),
        DriveRead::Failed { cause } => {
            let again = retry(
                t,
                ("browser-retry", W::Retry.text(locale)),
                size,
                host,
                BrowserIntent::Retry,
            );
            page::failed(
                t,
                (
                    "browser-failed",
                    W::Unavailable.text(locale),
                    cause.as_str(),
                ),
                size,
                again,
                locale,
            )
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
            page::refused(t, ("browser-denied", cause.as_str()), size, ask, locale)
        },
        DriveRead::Ready | DriveRead::Offline { .. } if page.items.is_empty() => {
            // Why: a search that finds nothing says so in the Drive's own
            // words, not those of a filter.
            let title = if input.search.text.trim().is_empty() {
                empty_words(page).text(locale)
            } else {
                DrivePageWords::NoMatches.text(locale)
            };
            Empty::new("browser-empty", title, W::EmptyHint.text(locale))
                .glyph(&kit_glyphs::FOLDER)
                .build(t, size)
        },
        DriveRead::Ready | DriveRead::Offline { .. } => match page.layout {
            BrowserLayout::Grid => col()
                .key(ITEMS_KEY)
                .label(W::Items.text(locale))
                .w_full()
                .child(grid(t, (page, input), host, size, layer)),
            BrowserLayout::List => table(t, (page, input), host, size, layer),
        },
    }
}
