//! The form's footer, under a hairline below the scrolling fields: what
//! still needs attention, a failed save and the unsaved line, then Cancel
//! and Save; and the discard confirm in the overlay layer.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::layout::edge_rule;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::{button, problem_line, say};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::validate::Found;
use crate::scheduled::form::words::{RoutineFormWords as W, one};

pub(super) fn footer<S: RoutineFormHost>(
    t: &Tokens,
    form: &RoutineForm,
    size: SizeClass,
    found: &Found,
) -> El {
    let l = form.locale;
    let mut lines = col()
        .key("routine-footer-lines")
        .grow(1.0)
        .gap(t.layout.space.xs);
    if form.attempted && !found.is_empty() {
        lines = lines.child(problem_line(
            t,
            "routine-attention",
            say(l, W::Attention).to_owned(),
            size,
        ));
    }
    if let Some(cause) = &form.fault {
        lines = lines.child(problem_line(
            t,
            "routine-fault",
            one(W::SaveFailed, l, ("cause", cause)),
            size,
        ));
    }
    if form.dirty() {
        lines = lines.child(typography::caption(t, size, say(l, W::Dirty)).key("routine-dirty"));
    }
    let save_label = if form.saving { W::Saving } else { W::Save };
    let cancel = button(
        t,
        ("routine-cancel", say(l, W::Cancel), ButtonKind::Ghost),
        (form.saving, false, size),
        |s: &mut S| dispatch(s, I::Cancel),
    );
    let save = button(
        t,
        ("routine-save", say(l, save_label), ButtonKind::Primary),
        (!form.can_save(), form.saving, size),
        |s: &mut S| dispatch(s, I::Save),
    );
    let buttons = row()
        .key("routine-actions")
        .gap(t.layout.space.sm)
        .justify_end()
        .child(cancel)
        .child(save);
    let bar = if size.is_compact() {
        col()
    } else {
        row().center_y()
    };
    let bar = bar
        .key("routine-footer")
        .w_full()
        .pt(t.layout.space.sm)
        .gap(t.layout.space.sm)
        .child(lines)
        .child(buttons);
    col()
        .key("routine-footer-bar")
        .w_full()
        .gap(t.layout.space.xs)
        .child(edge_rule(t, "routine-footer-rule"))
        .child(bar)
}

pub(super) fn discard<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, layer: &mut Vec<El>) {
    let l = form.locale;
    Dialog::new("routine-discard", say(l, W::DiscardTitle))
        .open(form.discard_open)
        .description(say(l, W::DiscardText))
        .on_close(|s: &mut S| dispatch(s, I::KeepEditing))
        .action(
            DialogAction::new("routine-discard-keep", say(l, W::DiscardKeep))
                .on_press(|s: &mut S| dispatch(s, I::KeepEditing)),
        )
        .action(
            DialogAction::new("routine-discard-confirm", say(l, W::DiscardConfirm))
                .kind(ActionKind::Danger)
                .on_press(|s: &mut S| dispatch(s, I::ConfirmDiscard)),
        )
        .build(t, layer);
}

