//! A row's menu (run now, move to this computer for a task another device
//! runs, pause or resume, duplicate, delete) behind its More button, and the
//! confirm a delete asks before anything goes.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use crate::governance::{icon_hit, icon_size};
use crate::scheduled::model::{DeleteAsk, RoutineRow, RoutineState, ScheduledList};
use crate::scheduled::strings::{ScheduledWords as W, count, one, word};
use crate::scheduled::{Dispatch, ScheduledIntent};

pub const DELETE_DIALOG_KEY: &str = "scheduled-delete";

/// One command of a row's menu, as the popover lists it and as a host that
/// presents the menu itself (a phone's sheet) does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowCommand {
    pub key: String,
    pub label: &'static str,
    pub intent: ScheduledIntent,
    pub disabled: bool,
    pub danger: bool,
}

#[must_use]
pub fn row_menu_label(r: &RoutineRow, l: Locale) -> String {
    one(l, W::RowMenu, ("name", &r.name))
}

// Why: run now, move here for a task another device runs, pause or resume,
// duplicate, then delete, in the order every host lists them.
#[must_use]
pub fn row_commands(r: &RoutineRow, l: Locale) -> Vec<RowCommand> {
    let key = format!("routine-{}", r.id.as_str());
    let id = || r.id.clone();
    let command = |part: &str, words: W, intent: ScheduledIntent| RowCommand {
        key: format!("{key}-{part}"),
        label: word(l, words),
        intent,
        disabled: false,
        danger: false,
    };
    let toggle = if r.state == RoutineState::Paused {
        command("resume", W::Resume, ScheduledIntent::Resume(id()))
    } else {
        RowCommand {
            disabled: matches!(r.state, RoutineState::Finished | RoutineState::Error),
            ..command("pause", W::Pause, ScheduledIntent::Pause(id()))
        }
    };
    let delete = RowCommand {
        danger: true,
        ..command("delete", W::Delete, ScheduledIntent::AskDelete(id()))
    };
    let move_here = r
        .elsewhere
        .then(|| command("move-here", W::MoveHere, ScheduledIntent::MoveHere(id())));
    std::iter::once(command("run", W::RunNow, ScheduledIntent::RunNow(id())))
        .chain(move_here)
        .chain([
            toggle,
            command("duplicate", W::Duplicate, ScheduledIntent::Duplicate(id())),
            delete,
        ])
        .collect()
}

pub(crate) fn row_menu<S: 'static>(
    t: &Tokens,
    r: &RoutineRow,
    (open, size, l): (bool, SizeClass, Locale),
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let key = format!("routine-{}", r.id.as_str());
    let label = row_menu_label(r, l);
    let id = r.id.clone();
    let trigger = IconButtonProps::new(format!("{key}-more"), &glyphs::MORE, label.clone())
        .kind(IconButtonKind::Ghost)
        .size(icon_size(size))
        .expanded(open)
        .view(t, move |s: &mut S| {
            send(s, ScheduledIntent::ToggleMenu(id.clone()));
        })
        .min_w(icon_hit(t, size))
        .min_h(icon_hit(t, size));
    let mut menu = Menu::new(format!("{key}-menu"), label, trigger)
        .open(open)
        .on_close(move |s: &mut S| send(s, ScheduledIntent::CloseMenu));
    for command in row_commands(r, l) {
        if command.danger {
            menu = menu.separator(format!("{key}-menu-end"));
        }
        let intent = command.intent;
        menu = menu.item(
            MenuItem::new(command.key, command.label)
                .on_select(move |s: &mut S| send(s, intent.clone()))
                .disabled(command.disabled)
                .danger(command.danger),
        );
    }
    menu.build(t, layer)
}

fn delete_title(model: &ScheduledList, ask: &DeleteAsk) -> String {
    let l = model.locale;
    match ask {
        DeleteAsk::Selected => count(l, W::DeleteSelectedTitle, model.selected.len()),
        DeleteAsk::One(id) => {
            let name = model
                .rows
                .iter()
                .find(|r| r.id == *id)
                .map_or("", |r| r.name.as_str());
            one(l, W::DeleteTitle, ("name", name))
        },
    }
}

// Why: Cancel stands first and takes focus, as a destructive confirm's
// does, so a stray Enter keeps the tasks.
pub fn delete_dialog<S: 'static>(
    t: &Tokens,
    (title, open, l): (String, bool, Locale),
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    Dialog::new(DELETE_DIALOG_KEY, title)
        .size_class(size)
        .open(open)
        .description(word(l, W::DeleteBody))
        .on_close(move |s: &mut S| send(s, ScheduledIntent::CancelDelete))
        .action(
            DialogAction::new("scheduled-delete-cancel", word(l, W::Cancel))
                .on_press(move |s: &mut S| send(s, ScheduledIntent::CancelDelete)),
        )
        .action(
            DialogAction::new("scheduled-delete-confirm", word(l, W::Delete))
                .kind(ActionKind::Danger)
                .on_press(move |s: &mut S| send(s, ScheduledIntent::ConfirmDelete)),
        )
        .build(t, layer);
}

pub(crate) fn list_delete<S: 'static>(
    t: &Tokens,
    model: &ScheduledList,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    let (title, open) = model
        .confirm
        .as_ref()
        .map_or((String::new(), false), |ask| {
            (delete_title(model, ask), true)
        });
    delete_dialog(t, (title, open, model.locale), size, send, layer);
}
