//! The browser's edits in progress: the rename field where the name
//! stands, the folder picker a move opens, and the bulk bar a selection
//! brings in the place of the scopes, at their height.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, LiveRegion, col, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::{body_strong, section_title};

use super::super::states::button;
use super::items::item_key;
use super::model::{BrowserItem, BrowserPage};
use super::model_edits::FolderChoice;
use super::strings::BrowserWords as W;
use super::{BrowserHost, BrowserInput, BrowserIntent, ROOT_ROW};
use crate::transcript::RowRef;

fn act<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    size: SizeClass,
    send: super::Send<S>,
    intent: BrowserIntent,
) -> El {
    button(
        t,
        &ButtonProps::new(key.to_owned(), label.to_owned()).kind(kind),
        size,
        move |s: &mut S| {
            send(s, intent.clone());
        },
    )
}

// Why: the name's own field, drawn where the name stands; Enter keeps the
// name typed and Escape leaves the old one.
pub(super) fn rename<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    item: &BrowserItem,
    (input, host): (&BrowserInput<'_>, BrowserHost<S>),
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let send = host.send;
    let key = item_key(item.id.as_str());
    let field = TextFieldProps::new(
        format!("{key}-rename"),
        W::RenameField.say(locale, &[("name", &item.name)]),
    )
    .labelless()
    .autofocus()
    .view_with(t, input.rename, host.rename, |field| {
        field
            .on_submit(move |s: &mut S, _| send(s, BrowserIntent::SaveRename))
            .on_key(move |s: &mut S, ev: &KeyEvent, _| {
                let cancel = matches!(ev.key, Key::Escape);
                if cancel {
                    send(s, BrowserIntent::CancelRename);
                }
                cancel
            })
    })
    .grow(1.0)
    .shrink()
    .min_w(t.layout.space.none);
    row()
        .key(format!("{key}-renaming"))
        .role("group")
        .label(item.name.clone())
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(field)
        .child(act(
            t,
            (
                "browser-rename-save",
                W::RenameSave.text(locale),
                ButtonKind::Primary,
            ),
            size,
            send,
            BrowserIntent::SaveRename,
        ))
        .child(act(
            t,
            (
                "browser-rename-cancel",
                W::RenameCancel.text(locale),
                ButtonKind::Ghost,
            ),
            size,
            send,
            BrowserIntent::CancelRename,
        ))
}

fn folder<S: 'static>(
    t: &Tokens,
    choice: &FolderChoice,
    size: SizeClass,
    send: super::Send<S>,
) -> El {
    let id = choice.id.clone();
    let depth = f32::from(u16::try_from(choice.depth).unwrap_or(u16::MAX));
    ListRow::new(
        format!("browser-move-{}", choice.id.as_str()),
        choice.name.clone(),
    )
    .leading(
        row().pl(t.layout.space.md * depth).child(
            icon(&glyphs::FOLDER, t.icons.md)
                .color(t.kit.c.icon_muted)
                .a11y_hidden(),
        ),
    )
    .size_class(size)
    .on_press(move |s: &mut S| send(s, BrowserIntent::MoveTo(id.clone())))
    .build(t)
}

pub(super) fn mover<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    folders: &[FolderChoice],
    size: SizeClass,
    send: super::Send<S>,
) -> El {
    let locale = page.locale;
    // Why: the Drive's own level is a place to move to, so a document in a
    // folder can come out of it.
    let root = FolderChoice {
        id: RowRef(ROOT_ROW.to_owned()),
        name: W::MoveRoot.text(locale).to_owned(),
        depth: 0,
    };
    col()
        .key("browser-move")
        .role("dialog")
        .label(W::MoveTitle.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .child(section_title(t, size, W::MoveTitle.text(locale)).level(2))
        .child(
            col()
                .key("browser-move-folders")
                .role("list")
                .label(W::MoveTitle.text(locale))
                .w_full()
                .child(folder(t, &root, size, send))
                .children(folders.iter().map(|f| folder(t, f, size, send))),
        )
        .child(row().child(act(
            t,
            (
                "browser-move-cancel",
                W::MoveCancel.text(locale),
                ButtonKind::Ghost,
            ),
            size,
            send,
            BrowserIntent::CancelMove,
        )))
}

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
pub(super) fn bulk<S: 'static>(
    t: &Tokens,
    page: &BrowserPage,
    size: SizeClass,
    send: super::Send<S>,
) -> Option<El> {
    if page.selected.is_empty() {
        return None;
    }
    let locale = page.locale;
    let count = page.selected.len().to_string();
    let word = if page.selected.len() == 1 {
        W::SelectedOne
    } else {
        W::SelectedOther
    };
    let said = word.say(locale, &[("count", &count)]);
    let mut bar = row()
        .key("browser-bulk")
        .role("toolbar")
        .label(said.clone())
        .live_region(LiveRegion::Polite)
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(body_strong(t, size, said).a11y_hidden())
        .child(row().grow(1.0));
    if !page.all_selected() {
        bar = bar.child(act(
            t,
            (
                "browser-select-all",
                W::SelectAll.text(locale),
                ButtonKind::Ghost,
            ),
            size,
            send,
            BrowserIntent::SelectAll,
        ));
    }
    // Why: each bulk action is offered only when every row selected allows
    // it, so none is refused in part.
    if page.selection_allows(|i| i.can_edit) {
        bar = bar.child(act(
            t,
            (
                "browser-bulk-move",
                W::Move.text(locale),
                ButtonKind::Secondary,
            ),
            size,
            send,
            BrowserIntent::MoveSelected,
        ));
    }
    if page.selection_allows(|i| i.can_trash) {
        bar = bar.child(act(
            t,
            (
                "browser-bulk-trash",
                W::Trash.text(locale),
                ButtonKind::Danger,
            ),
            size,
            send,
            BrowserIntent::TrashSelected,
        ));
    }
    Some(bar.child(act(
        t,
        (
            "browser-bulk-clear",
            W::ClearSelection.text(locale),
            ButtonKind::Ghost,
        ),
        size,
        send,
        BrowserIntent::ClearSelection,
    )))
}
