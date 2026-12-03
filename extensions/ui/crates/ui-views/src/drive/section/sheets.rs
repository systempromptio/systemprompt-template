//! The sheets a row and the toolbar open: a row's actions, what New adds,
//! the order, a name asked, and the folder a move or a copy goes to.

use systemprompt_ui_components::action_sheet::{self, ActionRow};
use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::glyphs::{CHEVRON_LEFT, FOLDER_PLUS, PENCIL, SHARE, TRASH};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, TextEdit, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::model::{Access, DocKind, Entry, SortKey};
use systemprompt_ui_sections::drive::{
    DriveIntent, DrivePort, DriveState, MovePicker, NameAsk, NameForm,
};

use super::Cx;
use super::kit::{act, failure, held, press, props};
use super::words::DriveWords as W;

const TRASH_KEY: &str = "drive-menu-trash";

// Why: the rows a picker shows while its folder is read.
const PICKER_ROWS: usize = 3;

fn naming<P: DrivePort>(port: &mut P) -> &mut TextEdit {
    &mut port.drive().naming
}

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

pub(super) fn name<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    form: &NameForm,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let (_, send) = cx;
    let field = TextFieldProps::new("drive-name-field", W::NameLabel.text(l))
        .error(form.error.map(|problem| problem.text(l)))
        .autofocus()
        .view_with(t, &state.naming, naming::<P>, |input| {
            input.on_submit(move |port: &mut P, _| send(port, DriveIntent::SubmitName))
        });
    let save = match form.ask {
        NameAsk::Rename(_) => W::Save,
        NameAsk::NewFolder | NameAsk::NewDocument(_) => W::Create,
    };
    let buttons = row()
        .key("drive-name-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .justify_end()
        .child(act(
            t,
            ("drive-name-cancel", W::Cancel.text(l), ButtonKind::Ghost),
            None,
            cx,
            DriveIntent::CloseSheet,
        ))
        .child(act(
            t,
            ("drive-name-save", save.text(l), ButtonKind::Primary),
            None,
            cx,
            DriveIntent::SubmitName,
        ));
    vec![field, buttons]
}

// Why: the folder offered is named, with the way up while there is one;
// its folders open on a press and the destination is confirmed below them.
pub(super) fn picker<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    picker: &MovePicker,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let (size, send) = cx;
    let here = picker
        .trail
        .last()
        .map_or_else(|| W::Top.text(l).to_owned(), |crumb| crumb.name.clone());
    let mut out = vec![
        typography::body_strong(t, size, here.clone())
            .key("drive-picker-here")
            .role("heading")
            .level(2)
            .label(here),
    ];
    if !picker.trail.is_empty() {
        let above = picker
            .trail
            .iter()
            .rev()
            .nth(1)
            .map_or_else(|| W::Top.text(l).to_owned(), |crumb| crumb.name.clone());
        let back = W::BackTo.say(l, &[("folder", &above)]);
        out.push(command(
            t,
            ("drive-picker-up", &back),
            Some(&CHEVRON_LEFT),
            cx,
            DriveIntent::PickerUp,
        ));
    }
    match (&picker.folders, picker.failed) {
        (_, Some(problem)) => {
            out.push(failure(
                t,
                ("drive-picker-failed", W::ListFailed),
                problem,
                l,
                cx,
                None,
            ));
        },
        (None, None) => out.push(skeleton_list(
            t,
            "drive-picker-loading",
            W::Loading.text(l),
            RowKind::Title,
            PICKER_ROWS,
        )),
        (Some(folders), None) if folders.is_empty() => {
            out.push(typography::meta(t, size, W::NoFolders.text(l)).key("drive-picker-empty"));
        },
        (Some(folders), None) => out.extend(folders.iter().map(|folder| {
            let key = format!("drive-picker-{}", folder.id);
            command(
                t,
                (&key, &folder.name),
                Some(&glyphs::FOLDER),
                cx,
                DriveIntent::PickerOpen(folder.id.clone()),
            )
        })),
    }
    let confirm = if picker.copy {
        W::CopyHere
    } else {
        W::MoveHere
    };
    let go = props(
        ("drive-picker-confirm", confirm.text(l), ButtonKind::Primary),
        None,
        size,
    )
    .view(t, press(send, DriveIntent::PickerConfirm));
    out.push(row().w_full().justify_end().child(held(t, size, go)));
    out
}
