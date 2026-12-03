//! The Add a fact form.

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
use super::model::FactForm;
use super::strings::BrainWords as W;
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
            let at = RowRef(kind.clone());
            Chip::new(format!("form-kind-{kind}"), kind.clone())
                .size(ChipSize::Md)
                .selected(form.kind.as_ref() == Some(kind))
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
    let subject = TextFieldProps::new("form-subject", W::FormSubject.text(locale))
        .hint(W::FormSubjectHint.text(locale))
        .error(form.invalid.clone())
        .view_with(t, &form.subject, host.subject, |input| input);
    let statement = TextFieldProps::new("form-statement", W::FormStatement.text(locale)).view_with(
        t,
        &form.statement,
        host.statement,
        |input| input.on_submit(move |state: &mut S, _| send(state, BrainIntent::SubmitFact)),
    );
    let label = if form.sending {
        W::FormSending
    } else {
        W::FormSend
    };
    let ready = form.kind.is_some()
        && !form.subject.text.trim().is_empty()
        && !form.statement.text.trim().is_empty();
    let mut body = col()
        .key("form-body")
        .w_full()
        .gap(t.layout.space.sm)
        .child(kinds(t, form, host, (size, locale)))
        .child(subject)
        .child(statement);
    if let Some(failure) = form.refused {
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
    Card::new(FORM_KEY)
        .title(W::AddFact.text(locale), None)
        .child(body)
        .action(small(
            t,
            ("form-send", label.text(locale), ButtonKind::Primary),
            (!ready || form.sending, form.sending),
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
