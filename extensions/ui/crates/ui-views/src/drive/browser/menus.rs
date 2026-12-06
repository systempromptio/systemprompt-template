//! The browser's menus: each document's (open, rename, move, copy, copy the
//! link, export to PDF or Markdown, ask the agent, share, transfer, trash or
//! restore, as its access allows; a folder's
//! open, rename and move) and New
//! (document, spreadsheet, presentation, folder, upload) and the order, the
//! current one checked. Each item hands the host an intent; a menu's open
//! state is the host's.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::items::item_key;
use super::model::{BrowserItem, BrowserPage, BrowserSort, DocType};
use super::strings::BrowserWords as W;
use super::{BrowserIntent, Send};
use crate::transcript::RowRef;

fn item<S: 'static>(key: String, label: &str, intent: BrowserIntent, send: Send<S>) -> MenuItem {
    MenuItem::new(key, label.to_owned()).on_select(move |s: &mut S| send(s, intent.clone()))
}

// Why: a menu entry: its key's tail, its words and the intent it makes.
type Action = (&'static str, W, fn(RowRef) -> BrowserIntent);

fn actions(page: &BrowserPage, entry: &BrowserItem) -> Vec<Action> {
    if entry.trashed {
        return vec![("restore", W::Restore, BrowserIntent::Restore)];
    }
    let mut list: Vec<Action> = vec![("open", W::Open, BrowserIntent::Open)];
    if entry.can_edit {
        list.push(("rename", W::Rename, BrowserIntent::Rename));
        list.push(("move", W::Move, BrowserIntent::Move));
    }
    // Why: the instance copies, links, shares and trashes documents, not
    // folders; a folder's menu opens, renames and moves it.
    if entry.kind == DocType::Folder {
        return list;
    }
    list.push(("copy", W::Copy, BrowserIntent::Copy));
    list.push(("link", W::CopyLink, BrowserIntent::CopyLink));
    list.extend(exports(entry.kind));
    list.push(("ask", W::AskAgent, BrowserIntent::AskAgent));
    if !matches!(page.read, super::super::DriveRead::Offline { .. }) {
        list.push(("share", W::Share, BrowserIntent::Share));
    }
    if entry.can_trash {
        list.push(("transfer", W::Transfer, BrowserIntent::Transfer));
        list.push(("trash", W::Trash, BrowserIntent::Trash));
    }
    list
}

// Why: core renders every kind to PDF but an image or an opaque file, which
// hold no text, and a PDF is already one; Markdown holds a text document, a
// sheet's tables and a deck's outline.
fn exports(kind: DocType) -> Vec<Action> {
    let mut list: Vec<Action> = Vec::new();
    if !matches!(kind, DocType::Pdf | DocType::Image | DocType::Other) {
        list.push(("export-pdf", W::ExportPdf, BrowserIntent::ExportPdf));
        list.push((
            "export-md",
            W::ExportMarkdown,
            BrowserIntent::ExportMarkdown,
        ));
    }
    list
}

pub(super) fn row_menu<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    entry: &BrowserItem,
    (size, send): (SizeClass, Send<S>),
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    let base = item_key(entry.id.as_str());
    let label = W::More.say(locale, &[("name", &entry.name)]);
    let id = entry.id.clone();
    let open = page.menu.as_ref() == Some(&entry.id);
    let trigger = IconButtonProps::new(format!("{base}-more"), &glyphs::MORE, label.clone())
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| {
            let intent = if open {
                BrowserIntent::CloseMenu
            } else {
                BrowserIntent::OpenMenu(id.clone())
            };
            send(s, intent);
        });
    let trigger = super::items::touch(t, trigger, size);
    let mut menu = Menu::new(format!("{base}-menu"), label, trigger)
        .open(open)
        .row_height(
            size.is_compact()
                .then(|| super::super::touch_target(t, size)),
        )
        .on_close(move |s: &mut S| send(s, BrowserIntent::CloseMenu));
    for (key, word, make) in actions(page, entry) {
        let made = make(entry.id.clone());
        let mut it = item(format!("{base}-menu-{key}"), word.text(locale), made, send);
        if key == "trash" {
            it = it.danger(true).icon(&glyphs::TRASH);
        }
        menu = menu.item(it);
    }
    menu.build(t, layer)
}

pub(super) fn new_menu<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    (size, send): (SizeClass, Send<S>),
    layer: &mut Vec<El>,
) -> El {
    let locale = page.locale;
    let open = page.open.new;
    let trigger = super::super::states::button(
        t,
        &ButtonProps::new("browser-new", W::New.text(locale)).kind(ButtonKind::Primary),
        size,
        move |s: &mut S| send(s, BrowserIntent::ToggleNewMenu),
    );
    let entries = [
        ("document", W::NewDocument, BrowserIntent::NewDocument),
        ("sheet", W::NewSheet, BrowserIntent::NewSheet),
        ("slides", W::NewSlides, BrowserIntent::NewSlides),
        ("folder", W::NewFolder, BrowserIntent::NewFolder),
    ];
    let mut menu = Menu::new("browser-new-menu", W::New.text(locale), trigger)
        .open(open)
        .row_height(
            size.is_compact()
                .then(|| super::super::touch_target(t, size)),
        )
        .on_close(move |s: &mut S| send(s, BrowserIntent::ToggleNewMenu));
    for (i, (key, word, intent)) in entries.into_iter().enumerate() {
        if i == 3 {
            menu = menu.separator("browser-new-split");
        }
        menu = menu.item(item(
            format!("browser-new-{key}"),
            word.text(locale),
            intent,
            send,
        ));
    }
    menu = menu.item(item(
        "browser-upload".to_owned(),
        W::Upload.text(locale),
        BrowserIntent::Upload,
        send,
    ));
    menu.build(t, layer)
}

const ORDERS: [(&str, BrowserSort); 3] = [
    ("updated", BrowserSort::Updated),
    ("name", BrowserSort::Name),
    ("type", BrowserSort::Type),
];

pub(super) const fn sort_word(sort: BrowserSort) -> W {
    match sort {
        BrowserSort::Updated => W::SortUpdated,
        BrowserSort::Name => W::SortName,
        BrowserSort::Type => W::SortType,
    }
}

pub(super) fn sort_menu<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    (size, send): (SizeClass, Send<S>),
    layer: &mut Vec<El>,
) -> El {
    let l = page.locale;
    let label = W::SortBy.say(l, &[("order", sort_word(page.sort).text(l))]);
    let trigger = super::super::states::button(
        t,
        &ButtonProps::new("browser-sort", label.clone())
            .kind(ButtonKind::Secondary)
            .glyph(&glyphs::SORT),
        size,
        move |s: &mut S| send(s, BrowserIntent::ToggleSortMenu),
    )
    .expanded(page.open.sort);
    let mut menu = Menu::new("browser-sort-menu", label, trigger)
        .open(page.open.sort)
        .row_height(
            size.is_compact()
                .then(|| super::super::touch_target(t, size)),
        )
        .on_close(move |s: &mut S| send(s, BrowserIntent::ToggleSortMenu));
    for (key, order) in ORDERS {
        menu = menu.item(
            item(
                format!("browser-sort-{key}"),
                sort_word(order).text(l),
                BrowserIntent::SortBy(order),
                send,
            )
            .checked(page.sort == order),
        );
    }
    menu.build(t, layer)
}
