//! The sheets that ask for something: a name, and the folder a move or a
//! copy goes to. The command sheets are in the sibling `commands`.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::glyphs::CHEVRON_LEFT;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::{
    DriveIntent, DrivePort, DriveState, MovePicker, NameAsk, NameForm,
};

use super::Cx;
use super::commands::command;
use super::kit::{act, failure, held, press, props};
use super::words::DriveWords as W;

// Why: the rows a picker shows while its folder is read.
const PICKER_ROWS: usize = 3;

fn naming<P: DrivePort>(port: &mut P) -> &mut TextEdit {
    &mut port.drive().naming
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
#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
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
                (problem, l),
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
