//! Inheritance on a document: the switch that says whether the parent's
//! grants apply, and the kit's sheet dialog that turning it off opens,
//! which asks whether to copy what was inherited or start empty.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::sheet_dialog::{Outcome, SheetAction, SheetDialog};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::model::{KnowledgeAccessView, KnowledgeGrantTarget};
use super::words::AccessWords as W;
use super::{AccessDispatch, KnowledgeAccessIntent};

pub(super) fn switch<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    send: AccessDispatch<S>,
) -> Option<El> {
    let KnowledgeGrantTarget::Document { parent } = &view.target else {
        return None;
    };
    let l = view.locale;
    let from = parent.as_str();
    let on = view.inherit;
    let intent = if on {
        KnowledgeAccessIntent::AskInheritOff
    } else {
        KnowledgeAccessIntent::InheritOn
    };
    Some(
        SwitchProps::new(
            "knowledge-access-inherit",
            W::Inherit.say(l, &[("from", from)]),
            on,
        )
        .description(W::InheritHint.say(l, &[("from", from)]))
        .disabled(!view.can_manage())
        .view(t, move |s: &mut S| send(s, intent.clone())),
    )
}

pub(super) fn dialog<S: 'static>(
    t: &Tokens,
    view: &KnowledgeAccessView,
    (size, send): (SizeClass, AccessDispatch<S>),
    layer: &mut Vec<El>,
) {
    let KnowledgeGrantTarget::Document { parent } = &view.target else {
        return;
    };
    if !view.asking_inherit_off {
        return;
    }
    let l = view.locale;
    let text = W::InheritOffText.say(
        l,
        &[("name", view.name.as_str()), ("from", parent.as_str())],
    );
    SheetDialog::new("knowledge-access-inherit-off", W::InheritOffTitle.text(l))
        .description(text)
        .locale(l)
        .size_class(size)
        .open(true)
        .on_leave(move |s: &mut S, outcome: Outcome| {
            if outcome != Outcome::Confirm {
                send(s, KnowledgeAccessIntent::CancelInheritOff);
            }
        })
        .action(SheetAction::new(
            "knowledge-access-inherit-cancel",
            W::Cancel.text(l),
            move |s: &mut S| send(s, KnowledgeAccessIntent::CancelInheritOff),
        ))
        .action(
            SheetAction::new(
                "knowledge-access-inherit-empty",
                W::InheritEmpty.text(l),
                move |s: &mut S| send(s, KnowledgeAccessIntent::InheritOffEmpty),
            )
            .kind(ButtonKind::Secondary),
        )
        .action(
            SheetAction::new(
                "knowledge-access-inherit-copy",
                W::InheritCopy.text(l),
                move |s: &mut S| send(s, KnowledgeAccessIntent::InheritOffCopy),
            )
            .kind(ButtonKind::Primary),
        )
        .build(t, layer);
}
