//! The sheets a row and the toolbar open: a row's actions, what New adds,
//! the order, a name asked, and the folder a move or a copy goes to.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::glyphs::{CHEVRON_LEFT, FOLDER_PLUS};
use systemprompt_ui_components::list_row::ListRow;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, TextEdit, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::model::{Access, DocKind, Entry, SortKey};
use systemprompt_ui_sections::drive::{
    DriveIntent, DrivePort, DriveState, MovePicker, NameAsk, NameForm,
};

use super::Cx;
use super::kit::{act, failure, held, press, props};
use super::words::DriveWords as W;

// Why: the rows a picker shows while its folder is read.
const PICKER_ROWS: usize = 3;

fn naming<P: DrivePort>(port: &mut P) -> &mut TextEdit {
    &mut port.drive().naming
}

// Why: one command of a sheet: a touch-height row that sends its intent.
pub(super) fn command<P: DrivePort + 'static>(
    t: &Tokens,
    (key, label): (&str, &str),
    glyph: Option<&'static Icon>,
    (size, send): Cx<P>,
    intent: DriveIntent,
) -> El {
    let mut item = ListRow::new(key.to_owned(), label.to_owned())
        .size_class(size)
        .flush()
        .on_press(press(send, intent));
    if let Some(glyph) = glyph {
        item = item.leading(icon(glyph, t.icons.md).color(t.kit.c.icon_muted));
    }
    item.build(t)
}

// Why: a row offers only what the person's access to it allows.
pub(super) fn menu<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    entry: &Entry,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let id = entry.id.clone();
    let mut items = vec![(
        "drive-menu-open",
        W::Open,
        None,
        DriveIntent::Open(id.clone()),
    )];
    if entry.access >= Access::Edit {
        items.push((
            "drive-menu-rename",
            W::Rename,
            None,
            DriveIntent::AskRename(id.clone()),
        ));
        items.push((
            "drive-menu-move",
            W::Move,
            None,
            DriveIntent::AskMove(id.clone()),
        ));
    }
    if !entry.is_folder() {
        items.push((
            "drive-menu-copy",
            W::Copy,
            Some(&glyphs::COPY),
            DriveIntent::AskCopy(id.clone()),
        ));
    }
    if !entry.is_folder() && entry.access >= Access::Share {
        items.push((
            "drive-menu-share",
            W::Share,
            None,
            DriveIntent::AskShare(id.clone()),
        ));
    }
    items.push((
        "drive-menu-select",
        W::Select,
        Some(&glyphs::CHECK),
        DriveIntent::Select(id.clone()),
    ));
    if entry.access >= Access::Edit {
        items.push((
            "drive-menu-trash",
            W::Trash,
            None,
            DriveIntent::AskTrash(id),
        ));
    }
    items
        .into_iter()
        .map(|(key, words, glyph, intent)| command(t, (key, words.text(l)), glyph, cx, intent))
        .collect()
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
