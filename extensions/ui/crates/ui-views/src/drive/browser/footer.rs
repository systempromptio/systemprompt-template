//! Under the documents: Load more while the instance holds more, the sync's
//! line with its problem rows and the sync folder's line, which the Drive
//! keeps on this device. Offline, the sync reads as waiting.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::super::model::DriveRead;
use super::super::states::button;
use super::super::sync::{SyncAct, Tray, folder_line, sync_line};
use super::model::BrowserPage;
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserIntent};

pub(super) fn footer<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    host: BrowserHost<S>,
    size: SizeClass,
) -> Vec<El> {
    let locale = page.locale;
    let send = host.send;
    let press = move |s: &mut S, act: SyncAct| send(s, act.into());
    let mut out = Vec::new();
    if page.more {
        out.push(button(
            t,
            &ButtonProps::new("browser-more", W::LoadMore.text(locale)).kind(ButtonKind::Secondary),
            size,
            move |s: &mut S| send(s, BrowserIntent::LoadMore),
        ));
    }
    let tray = Tray {
        paused: matches!(page.read, DriveRead::Offline { .. }),
        open: page.sync.issues_open,
        locale,
    };
    out.push(sync_line(t, &page.sync.progress, tray, size, press));
    out.push(folder_line(t, &page.sync.folder, (size, locale), press));
    out
}
