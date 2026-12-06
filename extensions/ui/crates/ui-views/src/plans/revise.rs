//! Ask for changes: the field a person writes what should change in the
//! plan in, with Close and Send; Send is busy while the runner revises.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};

use super::look::press;
use super::words::PlanWords as W;
use super::{PlansPanelIntent as I, PlansPanelModel};

pub(super) type Field<'a, S> = Option<(&'a TextEdit, fn(&mut S) -> &mut TextEdit)>;

pub(super) fn revise<S: 'static>(
    t: &Tokens,
    model: &PlansPanelModel,
    field: Field<'_, S>,
    (size, send): (SizeClass, fn(&mut S, I)),
) -> Option<El> {
    if !model.revising {
        return None;
    }
    let (edit, lens) = field?;
    let l = model.locale;
    let sending = model.pressing == Some(I::ReviseSend);
    let empty = edit.text.trim().is_empty();
    let title = W::ReviseField.text(l);
    Some(
        col()
            .key("plan-revise")
            .role("group")
            .label(title)
            .w_full()
            .gap(t.layout.space.xs)
            .child(
                TextFieldProps::new("plan-revise-field", title)
                    .placeholder(title)
                    .disabled(sending)
                    .view(t, edit, lens),
            )
            .child(
                row()
                    .w_full()
                    .gap(t.layout.space.xs)
                    .justify_end()
                    .child(press(
                        t,
                        (
                            "plan-revise-close",
                            W::ReviseClose.text(l),
                            ButtonKind::Ghost,
                        ),
                        (sending, false),
                        size,
                        (send, I::ReviseClose),
                    ))
                    .child(press(
                        t,
                        (
                            "plan-revise-send",
                            W::ReviseSend.text(l),
                            ButtonKind::Primary,
                        ),
                        (empty, sending),
                        size,
                        (send, I::ReviseSend),
                    )),
            ),
    )
}
