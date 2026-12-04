//! The keep-running-when-closed row, a switch with the sentence that says
//! what it does, and the note the first close shows: the app keeps running,
//! with Keep running and Quit instead.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::words::UpdateFlowWords as W;
use super::{KeepRunningModel, UpdateFlowIntent as I};

pub const KEEP_RUNNING_KEY: &str = "keep-running";
pub const KEEP_RUNNING_NOTE_KEY: &str = "keep-running-note";

#[must_use]
pub fn keep_running_row<S: 'static>(
    t: &Tokens,
    model: &KeepRunningModel,
    send: fn(&mut S, I),
) -> El {
    let l = model.locale;
    let help = if model.on {
        W::KeepRunningOn
    } else {
        W::KeepRunningOff
    };
    SwitchProps::new(KEEP_RUNNING_KEY, W::KeepRunning.text(l), model.on)
        .description(help.text(l))
        .view(t, move |s: &mut S| send(s, I::ToggleKeepRunning))
}

// Why: Settings → Updates lays every switch out as the kit's settings row
// (label over description, switch at the card's trailing edge); this is the
// same switch, key and toggle as `keep_running_row`, in that row.
#[must_use]
pub fn keep_running_settings_row<S: 'static>(
    t: &Tokens,
    size: SizeClass,
    model: &KeepRunningModel,
    send: fn(&mut S, I),
) -> El {
    let l = model.locale;
    let help = if model.on {
        W::KeepRunningOn
    } else {
        W::KeepRunningOff
    };
    SwitchProps::new(KEEP_RUNNING_KEY, W::KeepRunning.text(l), model.on)
        .description(help.text(l))
        .row(t, size, move |s: &mut S| send(s, I::ToggleKeepRunning))
}

pub fn keep_running_note<S: 'static>(
    t: &Tokens,
    model: &KeepRunningModel,
    send: fn(&mut S, I),
    layer: &mut Vec<El>,
) {
    let l = model.locale;
    let app = [("app", model.app.as_str())];
    Dialog::new(KEEP_RUNNING_NOTE_KEY, W::CloseTitle.say(l, &app))
        .open(model.first_close)
        .description(W::CloseText.say(l, &app))
        .on_close(move |s: &mut S| send(s, I::KeepRunning))
        .action(
            DialogAction::new("keep-running-quit", W::CloseQuit.text(l))
                .on_press(move |s: &mut S| send(s, I::QuitInstead)),
        )
        .action(
            DialogAction::new("keep-running-keep", W::CloseKeep.text(l))
                .kind(ActionKind::Primary)
                .on_press(move |s: &mut S| send(s, I::KeepRunning)),
        )
        .build(t, layer);
}
