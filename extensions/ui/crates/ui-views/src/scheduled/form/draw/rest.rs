//! Where the routine runs (this computer, or the cloud farm with its
//! availability and why not), its inputs and outputs in the kit's row
//! editor, the credentials attached to it, and whether it is active.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::checkbox::CheckboxProps;
use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::radio::{RadioGroupProps, RadioOption};
use systemprompt_ui_components::row_editor::{
    EditorRow, EditorRowKind, RowEditor, RowEvents, repeated_flags,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::switch::SwitchProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::{At, button, problem_line, problem_text, say, section};
use crate::scheduled::credentials::{CredentialHealth, kind_word};
use crate::scheduled::form::intent::{RoutineFormHost, RoutineFormIntent as I, dispatch};
use crate::scheduled::form::model::{CloudFarm, FormLocation, IoRow, RoutineForm};
use crate::scheduled::form::validate::{RoutineFormField, pick};
use crate::scheduled::form::words::{RoutineFormWords as W, one};

fn cloud_text(form: &RoutineForm) -> String {
    let l = form.locale;
    match &form.choices.cloud {
        CloudFarm::Checking => say(l, W::CloudChecking).to_owned(),
        CloudFarm::Available => say(l, W::CloudText).to_owned(),
        CloudFarm::Unavailable { reason } => one(W::CloudUnavailable, l, ("reason", reason)),
    }
}

fn place_chips<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm) -> El {
    let l = form.locale;
    let chip = |(key, word, place): (&str, W, FormLocation)| {
        Chip::new(key.to_owned(), say(l, word))
            .size(ChipSize::Md)
            .size_class(SizeClass::Compact)
            .selected(form.location == place)
            .on_press(move |s: &mut S| dispatch(s, I::SetLocation(place)))
            .build(t)
    };
    let about = if form.location == FormLocation::Cloud {
        cloud_text(form)
    } else {
        say(l, W::LocalText).to_owned()
    };
    col()
        .key("routine-location")
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            row()
                .key("routine-location-chips")
                .role("radiogroup")
                .label(say(l, W::Where))
                .gap(t.layout.space.xs)
                .child(chip((
                    "routine-location-local",
                    W::Local,
                    FormLocation::Local,
                )))
                .child(chip((
                    "routine-location-cloud",
                    W::Cloud,
                    FormLocation::Cloud,
                ))),
        )
        .child(typography::caption(t, SizeClass::Compact, about).key("routine-location-about"))
}

pub(super) fn place<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let problem = pick(found, RoutineFormField::Location);
    let options = vec![
        RadioOption::new(say(l, W::Local)).description(say(l, W::LocalText)),
        RadioOption::new(say(l, W::Cloud)).description(cloud_text(form)),
    ];
    let at = usize::from(form.location == FormLocation::Cloud);
    let picker = if size.is_compact() {
        place_chips::<S>(t, form)
    } else {
        RadioGroupProps::new("routine-location", say(l, W::Where), options)
            .selected(Some(at))
            .disabled(form.saving)
            .invalid(problem.is_some())
            .view(t, |s: &mut S, i: usize| {
                let place = if i == 1 {
                    FormLocation::Cloud
                } else {
                    FormLocation::Local
                };
                dispatch(s, I::SetLocation(place));
            })
    };
    let mut part = section(t, "where", say(l, W::Where), size).child(picker);
    if let Some(problem) = problem {
        part = part.child(problem_line(
            t,
            "routine-location",
            problem_text(l, &problem),
            size,
        ));
    }
    part
}

fn flags(rows: &[IoRow]) -> Vec<bool> {
    let names: Vec<&str> = rows.iter().map(|r| r.name.text.trim()).collect();
    repeated_flags(&names)
}

fn inputs<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let twice = flags(&form.inputs);
    let rows = form
        .inputs
        .iter()
        .zip(twice)
        .map(|(r, repeated)| EditorRow {
            name: &r.name,
            value: Some(&r.value),
            repeated,
        })
        .collect();
    let events = RowEvents {
        name: |s: &mut S, i: usize| &mut s.routine_form().inputs[i].name,
        value: Some(|s: &mut S, i: usize| &mut s.routine_form().inputs[i].value),
        add: |s: &mut S| dispatch(s, I::AddInput),
        remove: |s: &mut S, i: usize| dispatch(s, I::RemoveInput(i)),
    };
    let editor = RowEditor::new(
        "routine-inputs",
        say(form.locale, W::Inputs),
        EditorRowKind::Variables,
        events,
    )
    .rows(rows)
    .locale(form.locale)
    .busy(form.saving)
    .size_class(size);
    let editor = if form.choices.max_rows > 0 {
        editor.max(form.choices.max_rows)
    } else {
        editor
    };
    editor.build(t)
}

fn outputs<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, size: SizeClass) -> El {
    let twice = flags(&form.outputs);
    let rows = form
        .outputs
        .iter()
        .zip(twice)
        .map(|(r, repeated)| EditorRow {
            name: &r.name,
            value: None,
            repeated,
        })
        .collect();
    let events = RowEvents {
        name: |s: &mut S, i: usize| &mut s.routine_form().outputs[i].name,
        value: None,
        add: |s: &mut S| dispatch(s, I::AddOutput),
        remove: |s: &mut S, i: usize| dispatch(s, I::RemoveOutput(i)),
    };
    let editor = RowEditor::new(
        "routine-outputs",
        say(form.locale, W::Outputs),
        EditorRowKind::List,
        events,
    )
    .rows(rows)
    .locale(form.locale)
    .busy(form.saving)
    .size_class(size);
    let editor = if form.choices.max_rows > 0 {
        editor.max(form.choices.max_rows)
    } else {
        editor
    };
    editor.build(t)
}

pub(super) fn rows<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let mut part = col()
        .key("routine-io")
        .w_full()
        .gap(t.layout.space.md)
        .child(inputs::<S>(t, form, size))
        .child(outputs::<S>(t, form, size));
    for (field, key) in [
        (RoutineFormField::Inputs, "routine-inputs"),
        (RoutineFormField::Outputs, "routine-outputs"),
    ] {
        if let Some(problem) = pick(found, field) {
            part = part.child(problem_line(t, key, problem_text(l, &problem), size));
        }
    }
    part
}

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
    let mut part = section(t, "credentials", say(l, W::Credentials), size);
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
    part.child(button(
        t,
        (
            "routine-manage-credentials",
            say(l, W::ManageCredentials),
            ButtonKind::Secondary,
        ),
        (false, false, size),
        |s: &mut S| dispatch(s, I::ManageCredentials),
    ))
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
        .view(t, |s: &mut S| dispatch(s, I::ToggleEnabled))
}
