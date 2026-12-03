//! Under the documents: Load more while the instance holds more, then a
//! quiet strip over a hairline with the sync's line (its problem rows under
//! it) and the sync folder's line, which the Drive keeps on this device.
//! Offline, the sync reads as waiting.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::super::model::DriveRead;
use super::super::states::button;
use super::super::sync::{SyncAct, Tray, folder_line, sync_line};
use super::model::BrowserPage;
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserIntent};

pub(super) fn more<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> Option<El> {
    let send = host.send;
    page.more.then(|| {
        row().key("browser-more-line").w_full().child(button(
            t,
            &ButtonProps::new("browser-more", W::LoadMore.text(page.locale))
                .kind(ButtonKind::Secondary),
            size,
            move |s: &mut S| send(s, BrowserIntent::LoadMore),
        ))
    })
}

pub(super) fn footer<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> El {
    let s = &t.layout.space;
    let send = host.send;
    let press = move |st: &mut S, act: SyncAct| send(st, act.into());
    let tray = Tray {
        paused: matches!(page.read, DriveRead::Offline { .. }),
        open: page.sync.issues_open,
        locale: page.locale,
    };
    col()
        .key("browser-footer")
        .w_full()
        .pt(s.sm)
        .gap(s.xs)
        .border_sides(
            [t.layout.hairline, s.none, s.none, s.none],
            t.kit.c.border_muted,
        )
        .child(sync_line(t, &page.sync.progress, tray, size, press))
        .child(folder_line(
            t,
            &page.sync.folder,
            (size, page.locale),
            press,
        ))
}
