//! The credentials attached to the routine, with the way to manage them at
//! the section's title, and whether it is active as a switch row.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::{At, button, problem_line, problem_text, say, section_with};
use crate::scheduled::credentials::{CredentialHealth, kind_word};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::RoutineForm;
use crate::scheduled::form::validate::{RoutineFormField, pick};
use crate::scheduled::form::words::RoutineFormWords as W;

fn attach<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, (i, size): (usize, SizeClass)) -> El {
    let l = form.locale;
    let Some(credential) = form.choices.credentials.get(i) else {
        return col();
    };
    let mut about = kind_word(l, credential.kind).to_owned();
    match credential.health {
        CredentialHealth::Ready => {},
        CredentialHealth::Expired => about = format!("{about}, {}", say(l, W::CredentialExpired)),
        CredentialHealth::Missing => about = format!("{about}, {}", say(l, W::CredentialMissing)),
    }
    let key = format!("routine-credential-{i}");
    if size.is_compact() {
        return col()
            .key(format!("{key}-group"))
            .gap(t.layout.space.xs)
            .child(
                Chip::new(key.clone(), credential.name.clone())
                    .size(ChipSize::Md)
                    .size_class(size)
                    .selected(credential.attached)
                    .on_press(move |s: &mut S| dispatch(s, I::ToggleCredential(i)))
                    .build(t),
            )
            .child(typography::caption(t, size, about).key(format!("{key}-about")));
    }
    CheckboxProps::new(key, credential.name.clone(), credential.attached)
        .description(about)
        .disabled(form.saving)
        .view(t, move |s: &mut S| dispatch(s, I::ToggleCredential(i)))
}

pub(super) fn credentials<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let manage = button(
        t,
        (
            "routine-manage-credentials",
            say(l, W::ManageCredentials),
            ButtonKind::Secondary,
        ),
        (false, false, size),
        |s: &mut S| dispatch(s, I::ManageCredentials),
    );
    let mut part = section_with(t, ("credentials", say(l, W::Credentials)), size, Some(manage));
    if form.choices.credentials.is_empty() {
        part = part.child(
            typography::caption(t, size, say(l, W::CredentialsEmpty))
                .key("routine-credentials-empty"),
        );
    }
    for i in 0..form.choices.credentials.len() {
        part = part.child(attach::<S>(t, form, (i, size)));
    }
    if let Some(problem) = pick(found, RoutineFormField::Credentials) {
        part = part.child(problem_line(
            t,
            "routine-credentials",
            problem_text(l, &problem),
            size,
        ));
    }
    part
}

pub(super) fn active<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let l = form.locale;
    if size.is_compact() {
        // Why: the kit's switch is under a touch target at Compact; a chip
        // that holds its state is the same control at a finger's size.
        return col()
            .key("routine-active-group")
            .gap(t.layout.space.xs)
            .child(
                Chip::new("routine-active", say(l, W::Active))
                    .size(ChipSize::Md)
                    .size_class(size)
                    .selected(form.enabled)
                    .on_press(|s: &mut S| dispatch(s, I::ToggleEnabled))
                    .build(t),
            )
            .child(typography::caption(t, size, say(l, W::ActiveHint)).key("routine-active-hint"));
    }
    SwitchProps::new("routine-active", say(l, W::Active), form.enabled)
        .description(say(l, W::ActiveHint))
        .disabled(form.saving)
        .row(t, size, |s: &mut S| dispatch(s, I::ToggleEnabled))
}
