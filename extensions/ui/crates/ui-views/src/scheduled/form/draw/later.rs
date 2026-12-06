//! Retry, and the check and the event trigger: retry as a switch with its
//! tries and minutes apart, the other two drawn but disabled with the reason
//! where this app does not run them yet.

use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::options::{ow, problem_under, send};
use super::{At, field_section};
use crate::scheduled::form::intent::RoutineFormHost;
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::options_intent::OptionIntent as O;
use crate::scheduled::form::options_validate::OptionField;
use crate::scheduled::form::options_words::OptionWords as Ow;

pub(super) fn retry<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let o = &form.options;
    let switch = SwitchProps::new("routine-retry", ow(l, Ow::Retry), o.retry)
        .description(ow(l, Ow::RetryHint))
        .disabled(form.saving)
        .row(t, size, send::<S>(O::ToggleRetry));
    let mut part = col()
        .key("routine-retry-group")
        .w_full()
        .gap(t.layout.space.sm)
        .child(switch);
    if o.retry {
        let attempts = TextFieldProps::new("routine-retry-attempts", ow(l, Ow::RetryAttempts))
            .disabled(form.saving)
            .view(t, &o.attempts, |s: &mut S| {
                &mut s.routine_form().options.attempts
            });
        let minutes = TextFieldProps::new("routine-retry-minutes", ow(l, Ow::RetryMinutes))
            .disabled(form.saving)
            .view(t, &o.minutes, |s: &mut S| {
                &mut s.routine_form().options.minutes
            });
        part = part.child(
            row()
                .key("routine-retry-fields")
                .w_full()
                .gap(t.layout.space.sm)
                .child(attempts.grow(1.0))
                .child(minutes.grow(1.0)),
        );
    }
    part.children(problem_under(
        t,
        form,
        (found, OptionField::Retry, "routine-retry"),
        size,
    ))
}

// Why: the check and the event are drawn, not hidden; where this app does
// not run them the field is disabled and its hint says so.
pub(super) fn withheld<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm) -> El {
    let l = form.locale;
    let o = &form.options;
    let lent = &form.choices.options;
    let mut check =
        TextFieldProps::new("routine-check", ow(l, Ow::Check)).disabled(form.saving || !lent.check);
    if !lent.check {
        check = check.hint(ow(l, Ow::CheckWithheld));
    }
    let mut server = TextFieldProps::new("routine-event-server", ow(l, Ow::EventServer))
        .disabled(form.saving || !lent.event);
    if !lent.event {
        server = server.hint(ow(l, Ow::EventWithheld));
    }
    let name = TextFieldProps::new("routine-event-name", ow(l, Ow::EventName))
        .disabled(form.saving || !lent.event);
    col()
        .key("routine-later")
        .w_full()
        .gap(t.layout.space.sm)
        .child(check.view(t, &o.check, |s: &mut S| &mut s.routine_form().options.check))
        .child(
            field_section(t, "event", ow(l, Ow::Event))
                .child(server.view(t, &o.event_server, |s: &mut S| {
                    &mut s.routine_form().options.event_server
                }))
                .child(name.view(t, &o.event_name, |s: &mut S| {
                    &mut s.routine_form().options.event_name
                })),
        )
}
