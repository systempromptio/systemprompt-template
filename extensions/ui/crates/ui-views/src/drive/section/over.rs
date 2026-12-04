//! What the section has open over the page, for the host to present: a
//! sheet's title and content, or a confirmation's words and its answer.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::drive::{
    DriveIntent, DrivePort, DriveSheet, DriveState, MovePicker, NameAsk, NameForm, TrashAsk,
};

use super::kit::press;
use super::words::DriveWords as W;
use super::{Cx, commands, panels, share, sheets};

/// A sheet: a menu, a form or a panel.
pub struct SheetView {
    pub key: &'static str,
    pub title: String,
    pub children: Vec<El>,
}

impl std::fmt::Debug for SheetView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SheetView")
            .field("key", &self.key)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

/// A confirmation: what is asked and the intent a yes sends.
#[derive(Debug, Clone)]
pub struct ConfirmView {
    pub key: &'static str,
    pub title: String,
    pub body: String,
    pub cancel: String,
    pub confirm: String,
    pub destructive: bool,
    pub yes: DriveIntent,
}

/// What stands over the page.
pub enum Over {
    Sheet(SheetView),
    Confirm(ConfirmView),
}

impl std::fmt::Debug for Over {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sheet(sheet) => write!(f, "Sheet({})", sheet.key),
            Self::Confirm(ask) => write!(f, "Confirm({})", ask.key),
        }
    }
}

fn sheet(key: &'static str, title: impl Into<String>, children: Vec<El>) -> Over {
    Over::Sheet(SheetView {
        key,
        title: title.into(),
        children,
    })
}

fn trash(state: &DriveState, ask: &TrashAsk) -> Option<Over> {
    let l = state.locale;
    let body = match ask {
        TrashAsk::One(target) => {
            let entry = state.entry(target.id())?;
            let words = if entry.is_folder() {
                W::TrashFolder
            } else {
                W::TrashOne
            };
            words.say(l, &[("name", &entry.name)])
        },
        TrashAsk::Selected => {
            let count = state.selected.as_ref().map_or(0, Vec::len);
            W::TrashMany.say(l, &[("count", &count.to_string())])
        },
    };
    Some(Over::Confirm(ConfirmView {
        key: "drive-trash",
        title: W::TrashTitle.text(l).to_owned(),
        body,
        cancel: W::Cancel.text(l).to_owned(),
        confirm: W::Trash.text(l).to_owned(),
        destructive: true,
        yes: DriveIntent::ConfirmTrash,
    }))
}

fn name_sheet<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    form: &NameForm,
    cx: Cx<P>,
) -> Over {
    let title = match form.ask {
        NameAsk::NewFolder => W::NewFolder,
        NameAsk::NewDocument(kind) => W::new_document(kind),
        NameAsk::Rename(_) => W::RenameTitle,
    };
    sheet(
        "drive-name",
        title.text(state.locale),
        sheets::name(t, state, form, cx),
    )
}

fn move_sheet<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    picker: &MovePicker,
    cx: Cx<P>,
) -> Over {
    let title = if picker.copy {
        W::CopyTitle
    } else {
        W::MoveTitle
    };
    sheet(
        "drive-move",
        title.text(state.locale),
        sheets::picker(t, state, picker, cx),
    )
}

// Why: `None` while nothing is open, or its row or document has gone.
pub fn drive_over<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    cx: Cx<P>,
) -> Option<Over> {
    let l = state.locale;
    match &state.sheet {
        DriveSheet::None => None,
        DriveSheet::Menu(id) => {
            let entry = state.entry(id)?;
            Some(sheet(
                "drive-menu",
                entry.name.clone(),
                commands::menu(t, state, entry, cx),
            ))
        },
        DriveSheet::Create => Some(sheet(
            "drive-create",
            W::NewTitle.text(l),
            commands::create(t, state, cx),
        )),
        DriveSheet::Sort => Some(sheet(
            "drive-sort-sheet",
            W::SortTitle.text(l),
            commands::sort(t, state, cx),
        )),
        DriveSheet::Name(form) => Some(name_sheet(t, state, form, cx)),
        DriveSheet::Move(picker) => Some(move_sheet(t, state, picker, cx)),
        DriveSheet::Trash(ask) => trash(state, ask),
        DriveSheet::Share(sharing) => {
            let title = W::ShareTitle.say(l, &[("name", &sharing.name)]);
            Some(sheet(
                "drive-share-sheet",
                title,
                share::body(t, state, sharing, cx),
            ))
        },
        DriveSheet::Comments => {
            let open = state.reader.as_ref()?;
            Some(sheet(
                "drive-comments-sheet",
                W::Comments.text(l),
                panels::comments(t, state, open, cx),
            ))
        },
        DriveSheet::Revisions => {
            let open = state.reader.as_ref()?;
            Some(sheet(
                "drive-revisions-sheet",
                W::Revisions.text(l),
                panels::revisions(t, state, open, cx),
            ))
        },
        DriveSheet::RestoreRevision(_) => Some(Over::Confirm(ConfirmView {
            key: "drive-restore-ask",
            title: W::RestoreTitle.text(l).to_owned(),
            body: W::RestoreBody.text(l).to_owned(),
            cancel: W::Cancel.text(l).to_owned(),
            confirm: W::Restore.text(l).to_owned(),
            destructive: false,
            yes: DriveIntent::ConfirmRestoreRevision,
        })),
    }
}

// Why: the desktop's presentation: whatever is open is a dialog on the
// window's layer; closing it is the section's.
pub fn drive_dialogs<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    cx: Cx<P>,
    layer: &mut Vec<El>,
) {
    let (_, send) = cx;
    let close = press(send, DriveIntent::CloseSheet);
    match drive_over(t, state, cx) {
        None => {},
        Some(Over::Sheet(view)) => {
            let mut dialog = Dialog::new(view.key, view.title).open(true).on_close(close);
            for child in view.children {
                dialog = dialog.child(child);
            }
            dialog.build(t, layer);
        },
        Some(Over::Confirm(ask)) => {
            let kind = if ask.destructive {
                ActionKind::Danger
            } else {
                ActionKind::Primary
            };
            Dialog::new(ask.key, ask.title)
                .open(true)
                .description(ask.body)
                .on_close(close.clone())
                .action(
                    DialogAction::new(format!("{}-cancel", ask.key), ask.cancel).on_press(close),
                )
                .action(
                    DialogAction::new(format!("{}-confirm", ask.key), ask.confirm)
                        .kind(kind)
                        .on_press(press(send, ask.yes)),
                )
                .build(t, layer);
        },
    }
}
