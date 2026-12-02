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

fn item<S: 'static>(
    key: String,
    label: &str,
    intent: ScheduledIntent,
    send: Dispatch<S>,
) -> MenuItem {
    MenuItem::new(key, label).on_select(move |s: &mut S| send(s, intent.clone()))
}

pub(crate) fn row_menu<S: 'static>(
    t: &Tokens,
    r: &RoutineRow,
    (open, size, l): (bool, SizeClass, Locale),
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let key = format!("routine-{}", r.id.as_str());
    let label = one(l, W::RowMenu, ("name", &r.name));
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
    let toggle = if r.state == RoutineState::Paused {
        item(
            format!("{key}-resume"),
            word(l, W::Resume),
            ScheduledIntent::Resume(r.id.clone()),
            send,
        )
    } else {
        item(
            format!("{key}-pause"),
            word(l, W::Pause),
            ScheduledIntent::Pause(r.id.clone()),
            send,
        )
        .disabled(matches!(
            r.state,
            RoutineState::Finished | RoutineState::Error
        ))
    };
    let mut menu = Menu::new(format!("{key}-menu"), label, trigger)
        .open(open)
        .on_close(move |s: &mut S| send(s, ScheduledIntent::CloseMenu))
        .item(item(
            format!("{key}-run"),
            word(l, W::RunNow),
            ScheduledIntent::RunNow(r.id.clone()),
            send,
        ));
    if r.elsewhere {
        menu = menu.item(item(
            format!("{key}-move-here"),
            word(l, W::MoveHere),
            ScheduledIntent::MoveHere(r.id.clone()),
            send,
        ));
    }
    menu.item(toggle)
        .item(item(
            format!("{key}-duplicate"),
            word(l, W::Duplicate),
            ScheduledIntent::Duplicate(r.id.clone()),
            send,
        ))
        .separator(format!("{key}-menu-end"))
        .item(
            item(
                format!("{key}-delete"),
                word(l, W::Delete),
                ScheduledIntent::AskDelete(r.id.clone()),
                send,
            )
            .danger(true),
        )
        .build(t, layer)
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
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    Dialog::new(DELETE_DIALOG_KEY, title)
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
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    let (title, open) = model
        .confirm
        .as_ref()
        .map_or((String::new(), false), |ask| {
            (delete_title(model, ask), true)
        });
    delete_dialog(t, (title, open, model.locale), send, layer);
}
