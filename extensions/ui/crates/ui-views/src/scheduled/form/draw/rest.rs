//! Where the routine runs (this computer, or the cloud farm with its
//! availability and why not), its inputs and outputs in the kit's row
//! editor; its credentials and whether it is active are in `attach`.

use systemprompt_ui_components::chip::{Chip, ChipSize};
use systemprompt_ui_components::radio::{RadioGroupProps, RadioOption};
use systemprompt_ui_components::row_editor::{
    EditorRow, EditorRowKind, RowEditor, RowEvents, repeated_flags,
};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::{At, problem_line, problem_text, say, section};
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
    // Why: at Regular the radio group's own legend is the section's
    // heading; a second title over it said "Where it runs" twice.
    let mut part = if size.is_compact() {
        section(t, "where", say(l, W::Where), size).child(picker)
    } else {
        col()
            .key("routine-where")
            .role("group")
            .label(say(l, W::Where).to_owned())
            .w_full()
            .gap(t.layout.space.sm)
            .child(picker)
    };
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
    titled(
        t,
        ("inputs-section", say(form.locale, W::Inputs)),
        size,
        editor.build(t),
    )
}

// Why: each row list under its own title, so "Add" says what it adds; the
// editor's add button keeps its intrinsic width (its rows stay full width).
fn titled(t: &Tokens, (key, title): (&str, &str), size: SizeClass, editor: El) -> El {
    let editor = if size.is_compact() {
        editor
    } else {
        editor.items_start()
    };
    section(t, key, title, size).child(editor)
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
    titled(
        t,
        ("outputs-section", say(form.locale, W::Outputs)),
        size,
        editor.build(t),
    )
}

pub(super) fn rows<S: RoutineFormHost>(t: &Tokens, form: &RoutineForm, at: At<'_>) -> El {
    let (size, found) = at;
    let l = form.locale;
    let mut part = col()
        .key("routine-io")
        .w_full()
        .gap(t.layout.space.lg)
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
