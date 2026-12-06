//! The open fact's governing actions: Edit fields and Erase, asked twice.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::cards::small;
use super::detail_acts::asking;
use super::fields::{FieldHost, inputs};
use super::model::{FactAction, FactActs, FactRow, FieldsForm};
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainHost, BrainIntent, Dispatch, strings};

pub(super) fn erasure<S: 'static>(
    t: &Tokens,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let answers = vec![
        small(
            t,
            ("erase-yes", M::EraseYes.text(locale), ButtonKind::Danger),
            (false, false),
            size,
            (send, BrainIntent::Erase(fact.id.clone())),
        ),
        small(
            t,
            ("erase-no", W::Keep.text(locale), ButtonKind::Ghost),
            (false, false),
            size,
            (send, BrainIntent::KeepFact),
        ),
    ];
    asking(t, ("erase-ask", M::EraseAsk.text(locale)), answers, size)
}

pub(super) fn editor<S: 'static>(
    t: &Tokens,
    form: &FieldsForm,
    (size, locale): (SizeClass, Locale),
    host: BrainHost<S>,
) -> El {
    let send = host.send;
    let mut root = col()
        .key("edit-fields")
        .w_full()
        .gap(t.layout.space.sm)
        .children(inputs(
            t,
            form,
            (size, locale),
            FieldHost {
                prefix: "edit",
                slot: host.edit_field,
                send,
                flag: BrainIntent::EditFlag,
            },
        ));
    if let Some(failure) = form.refused {
        root = root.child(
            Callout::new(
                "edit-refused",
                CalloutTone::Danger,
                M::EditRefused.text(locale),
                strings::failure(locale, failure),
            )
            .next_step(strings::next(locale, failure))
            .size_class(size)
            .build(t),
        );
    }
    let label = if form.sending {
        M::Saving
    } else {
        M::SaveFields
    };
    root.child(
        row()
            .key("edit-answers")
            .gap(t.layout.space.xs)
            .flex_wrap()
            .child(small(
                t,
                ("edit-save", label.text(locale), ButtonKind::Primary),
                (!form.ready() || form.sending, form.sending),
                size,
                (send, BrainIntent::SaveFields),
            ))
            .child(small(
                t,
                ("edit-cancel", M::Cancel.text(locale), ButtonKind::Ghost),
                (form.sending, false),
                size,
                (send, BrainIntent::CancelEdit),
            )),
    )
}

pub(super) fn governing<S: 'static>(
    t: &Tokens,
    acts: &FactActs,
    fact: &FactRow,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> (Option<El>, Option<El>) {
    let acting = acts.acting;
    let held = acting.is_some();
    let edit = (acts.can_edit && fact.status.is_live()).then(|| {
        small(
            t,
            (
                "act-edit",
                M::EditFields.text(locale),
                ButtonKind::Secondary,
            ),
            (held, false),
            size,
            (send, BrainIntent::EditFields(fact.id.clone())),
        )
    });
    let erase = acts.can_erase.then(|| {
        let busy = acting == Some(FactAction::Erase);
        let label = if busy { M::Erasing } else { M::Erase };
        small(
            t,
            ("act-erase", label.text(locale), ButtonKind::Ghost),
            (held, busy),
            size,
            (send, BrainIntent::AskErase(fact.id.clone())),
        )
    });
    (edit, erase)
}
