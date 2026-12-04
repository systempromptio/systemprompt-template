//! The Add a fact form: the kind, the subject and the kind's own fields.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::card::Card;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::{Callout, CalloutTone};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::cards::small;
use super::fields::{FieldHost, inputs};
use super::model::FactForm;
use super::strings::{BrainWords as W, MoreWords as M};
use super::{BrainHost, BrainIntent, strings};
use crate::drive::touch_target;
use crate::transcript::RowRef;

pub(super) const FORM_KEY: &str = "brain-add-form";

fn kinds<S: 'static>(
    t: &Tokens,
    form: &FactForm,
    host: BrainHost<S>,
    (size, locale): (SizeClass, Locale),
) -> El {
    let send = host.send;
    if form.kinds.is_empty() {
        return typography::meta(t, size, W::FormNoKinds.text(locale))
            .key("form-kinds")
            .wrap();
    }
    row()
        .key("form-kinds")
        .role("group")
        .label(W::ColKind.text(locale))
        .gap(t.layout.space.xs)
        .flex_wrap()
        .children(form.kinds.iter().map(|kind| {
            let at = RowRef(kind.id.clone());
            Chip::new(format!("form-kind-{}", kind.id), kind.name.clone())
                .size(ChipSize::Md)
                .selected(form.kind.as_deref() == Some(kind.id.as_str()))
                .size_class(size)
                .on_press(move |state: &mut S| send(state, BrainIntent::FormKind(at.clone())))
                .build(t)
                .min_h(touch_target(t, size))
        }))
}

pub(super) fn fact_form<S: 'static>(
    t: &Tokens,
    form: &FactForm,
    host: BrainHost<S>,
    (size, locale): (SizeClass, Locale),
) -> El {
    let send = host.send;
    let mut body = col()
        .key("form-body")
        .w_full()
        .gap(t.layout.space.sm)
        .child(kinds(t, form, host, (size, locale)));
    match form.picked() {
        None => {
            body = body.child(
                typography::meta(t, size, M::FormPickKind.text(locale))
                    .key("form-pick")
                    .wrap(),
            );
        },
        Some(kind) => {
            let subject = TextFieldProps::new(
                "form-subject",
                M::FormSubjectOf.say(locale, &[("subject", &kind.subject)]),
            )
            .hint(W::FormSubjectHint.say(locale, &[("subject", &kind.subject)]))
            .error(form.fields.invalid.clone())
            .view(t, &form.subject, host.subject);
            body = body.child(subject).children(inputs(
                t,
                &form.fields,
                (size, locale),
                FieldHost {
                    prefix: "form",
                    slot: host.field,
                    send,
                    flag: BrainIntent::FormFlag,
                },
            ));
        },
    }
    if let Some(failure) = form.fields.refused {
        body = body.child(
            Callout::new(
                "form-refused",
                CalloutTone::Danger,
                W::FormRefused.text(locale),
                strings::failure(locale, failure),
            )
            .next_step(strings::next(locale, failure))
            .size_class(size)
            .build(t),
        );
    }
    let sending = form.fields.sending;
    let label = if sending { W::FormSending } else { W::FormSend };
    let ready =
        form.picked().is_some() && !form.subject.text.trim().is_empty() && form.fields.ready();
    Card::new(FORM_KEY)
        .title(W::AddFact.text(locale), None)
        .child(body)
        .action(small(
            t,
            ("form-send", label.text(locale), ButtonKind::Primary),
            (!ready || sending, sending),
            size,
            (send, BrainIntent::SubmitFact),
        ))
        .action(small(
            t,
            ("form-cancel", W::FormCancel.text(locale), ButtonKind::Ghost),
            (false, false),
            size,
            (send, BrainIntent::CloseForm),
        ))
        .build(t)
}
