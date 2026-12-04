//! The command sheets a row and the toolbar open: a row's actions, what New
//! adds and the order, each command the shared action row.

use systemprompt_ui_components::action_sheet::{self, ActionRow};
use systemprompt_ui_components::glyphs::{FOLDER_PLUS, PENCIL, SHARE, TRASH};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_sections::drive::model::{Access, DocKind, Entry, SortKey};
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState};

use super::Cx;
use super::kit::press;
use super::words::DriveWords as W;

const TRASH_KEY: &str = "drive-menu-trash";

// Why: one command of a sheet: the shared action row, sending its intent.
fn offer<P: DrivePort + 'static>(
    (key, label): (&str, &str),
    glyph: Option<&'static Icon>,
    (_, send): Cx<P>,
    intent: DriveIntent,
) -> ActionRow {
    let item = ActionRow::new(key.to_owned(), label.to_owned()).on_press(press(send, intent));
    match glyph {
        Some(glyph) => item.glyph(glyph),
        None => item,
    }
}

pub(super) fn command<P: DrivePort + 'static>(
    t: &Tokens,
    words: (&str, &str),
    glyph: Option<&'static Icon>,
    cx: Cx<P>,
    intent: DriveIntent,
) -> El {
    offer(words, glyph, cx, intent).build(t)
}

// Why: a row offers only what the person's access to it allows.
pub(super) fn menu<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    entry: &Entry,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let id = || entry.id.clone();
    let edits = entry.access >= Access::Edit;
    let file = !entry.is_folder();
    let offered = [
        (
            true,
            "drive-menu-open",
            W::Open,
            &glyphs::FOLDER_OPEN,
            DriveIntent::Open(id()),
        ),
        (
            edits,
            "drive-menu-rename",
            W::Rename,
            &PENCIL,
            DriveIntent::AskRename(id()),
        ),
        (
            edits,
            "drive-menu-move",
            W::Move,
            &glyphs::FOLDER,
            DriveIntent::AskMove(id()),
        ),
        (
            file,
            "drive-menu-copy",
            W::Copy,
            &glyphs::COPY,
            DriveIntent::AskCopy(id()),
        ),
        (
            file && entry.access >= Access::Share,
            "drive-menu-share",
            W::Share,
            &SHARE,
            DriveIntent::AskShare(id()),
        ),
        (
            true,
            "drive-menu-select",
            W::Select,
            &glyphs::CHECK,
            DriveIntent::Select(id()),
        ),
        (
            edits,
            TRASH_KEY,
            W::Trash,
            &TRASH,
            DriveIntent::AskTrash(id()),
        ),
    ];
    let commands =
        offered
            .into_iter()
            .filter(|offer| offer.0)
            .map(|(_, key, words, glyph, intent)| {
                offer((key, words.text(l)), Some(glyph), cx, intent).danger(key == TRASH_KEY)
            });
    action_sheet::rows(t, commands)
}

pub(super) fn create<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, cx: Cx<P>) -> Vec<El> {
    let l = state.locale;
    vec![
        command(
            t,
            ("drive-new-folder", W::NewFolder.text(l)),
            Some(&FOLDER_PLUS),
            cx,
            DriveIntent::AskNewFolder,
        ),
        command(
            t,
            ("drive-new-document", W::NewDocument.text(l)),
            Some(&glyphs::FILE_TEXT),
            cx,
            DriveIntent::AskNewDocument(DocKind::Markdown),
        ),
        command(
            t,
            ("drive-new-sheet", W::NewSheet.text(l)),
            Some(&glyphs::FILE_TEXT),
            cx,
            DriveIntent::AskNewDocument(DocKind::Sheet),
        ),
        command(
            t,
            ("drive-new-deck", W::NewDeck.text(l)),
            Some(&glyphs::FILE_TEXT),
            cx,
            DriveIntent::AskNewDocument(DocKind::Slides),
        ),
        command(
            t,
            ("drive-upload", W::Upload.text(l)),
            Some(&glyphs::PLUS),
            cx,
            DriveIntent::Upload,
        ),
    ]
}

pub(super) fn sort<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, cx: Cx<P>) -> Vec<El> {
    let l = state.locale;
    let arrow = if state.order.descending {
        &glyphs::CHEVRON_DOWN
    } else {
        &glyphs::CHEVRON_UP
    };
    [
        ("drive-sort-name", W::SortName, SortKey::Name),
        ("drive-sort-modified", W::SortModified, SortKey::Modified),
        ("drive-sort-kind", W::SortKind, SortKey::Kind),
    ]
    .into_iter()
    .map(|(key, words, by)| {
        let held = (state.order.key == by).then_some(arrow);
        command(t, (key, words.text(l)), held, cx, DriveIntent::SortBy(by))
    })
    .collect()
}
