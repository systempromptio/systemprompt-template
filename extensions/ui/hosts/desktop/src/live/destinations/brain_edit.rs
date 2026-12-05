//! Erasing a fact and editing its fields, and what the service answers to
//! those, to a dispute resolved and to a proposal replayed.

use systemprompt_harness::client::screen::brain::{BrainFailure, Load};
use systemprompt_identifiers::{BrainDisputeId, BrainFactId};
use systemprompt_models::brain::BrainFact;
use systemprompt_ui_views::brain::{
    BrainIntent, FactAction, FactFieldKind, FieldInput, FieldsForm, KindField,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::brain::{BrainEffect, BrainEvent};
use super::brain_actions::act;
use super::brain_intents::reload_facts;
use super::brain_rows::field_text;
use super::brain_views::refresh_views;
use super::brain_views_rows::{kind_info, title};

fn declared(app: &LiveApp, fact: &BrainFact) -> Vec<KindField> {
    app.brain
        .reads
        .kinds
        .ready()
        .into_iter()
        .flatten()
        .find(|k| k.kind == fact.kind)
        .map_or_else(
            || {
                fact.fields
                    .keys()
                    .map(|name| KindField {
                        name: name.clone(),
                        label: title(name),
                        kind: FactFieldKind::Text,
                        required: false,
                        fixed: false,
                    })
                    .collect()
            },
            |k| kind_info(k).fields,
        )
}

fn begin_edit(app: &mut LiveApp, at: &RowRef) {
    let Some(id) = crate::live::destinations::brain::fact_id(at) else {
        return;
    };
    let Some(fact) = app.brain.known_fact(&id).cloned() else {
        return;
    };
    let fields = declared(app, &fact)
        .iter()
        .map(|field| {
            let text = fact
                .fields
                .get(&field.name)
                .map(field_text)
                .unwrap_or_default();
            FieldInput::of(field, &text)
        })
        .collect();
    app.brain.refused = None;
    app.brain.editing = Some(id);
    app.brain.edit_form = FieldsForm {
        fields,
        ..FieldsForm::default()
    };
}

// JSON: a fact's fields are its kind's free-form field map.
fn value(field: &FieldInput) -> Option<serde_json::Value> {
    let text = field.edit.text.trim();
    match field.kind {
        Some(FactFieldKind::Bool) => Some(serde_json::Value::Bool(field.flag)),
        _ if text.is_empty() => None,
        Some(FactFieldKind::Number) => text
            .parse::<f64>()
            .ok()
            .and_then(serde_json::Number::from_f64)
            .map(serde_json::Value::Number)
            .or_else(|| Some(serde_json::Value::String(text.to_owned()))),
        _ => Some(serde_json::Value::String(text.to_owned())),
    }
}

// JSON: a fact's fields are its kind's free-form field map.
pub(super) fn typed(form: &FieldsForm) -> serde_json::Map<String, serde_json::Value> {
    form.fields
        .iter()
        .filter(|f| !f.fixed)
        .filter_map(|f| value(f).map(|v| (f.name.clone(), v)))
        .collect()
}

// JSON: a fact's fields are its kind's free-form field map.
pub(super) fn edits(form: &FieldsForm) -> serde_json::Map<String, serde_json::Value> {
    form.fields
        .iter()
        .filter(|f| !f.fixed)
        .filter_map(|f| match value(f) {
            Some(v) => Some((f.name.clone(), v)),
            None if !f.required => Some((f.name.clone(), serde_json::Value::Null)),
            None => None,
        })
        .collect()
}

fn save(app: &mut LiveApp) {
    let Some(id) = app.brain.editing.clone() else {
        return;
    };
    let form = &mut app.brain.edit_form;
    if !form.ready() {
        return;
    }
    form.sending = true;
    form.refused = None;
    let fields = Box::new(edits(form));
    app.push(Effect::Brain(BrainEffect::Edit { id, fields }));
}

fn flag(form: &mut FieldsForm, name: &str) {
    if let Some(field) = form.fields.iter_mut().find(|f| f.name == name) {
        field.flag = !field.flag;
    }
}

pub(super) fn intent(app: &mut LiveApp, intent: BrainIntent) {
    match intent {
        BrainIntent::AskErase(at) => {
            app.brain.refused = None;
            app.brain.removing = None;
            app.brain.disputing = None;
            app.brain.erasing = Some(at);
        },
        BrainIntent::Erase(at) => {
            if app.brain.erasing.as_ref() == Some(&at) {
                app.brain.erasing = None;
                act(app, &at, FactAction::Erase);
            }
        },
        BrainIntent::EditFields(at) => begin_edit(app, &at),
        BrainIntent::SaveFields => save(app),
        BrainIntent::CancelEdit => app.brain.editing = None,
        BrainIntent::EditFlag(name) => flag(&mut app.brain.edit_form, &name.0),
        _ => {},
    }
}

fn resolved(app: &mut LiveApp, id: &BrainDisputeId, result: Result<(), BrainFailure>) {
    let Some(resolving) = app
        .brain
        .resolving
        .as_mut()
        .filter(|r| r.id.0 == id.as_str())
    else {
        return;
    };
    match result {
        Ok(()) => {
            app.brain.resolving = None;
            reload_facts(app);
            refresh_views(app, false);
        },
        Err(failure) => {
            resolving.sending = None;
            resolving.refused = Some(failure);
        },
    }
}

fn edited(app: &mut LiveApp, id: BrainFactId, result: Result<(), BrainFailure>) {
    match result {
        Ok(()) => {
            if app.brain.editing.as_ref() == Some(&id) {
                app.brain.editing = None;
            }
            reload_facts(app);
            app.push(Effect::Brain(BrainEffect::Fact(id)));
        },
        Err(failure) => {
            if app.brain.editing.as_ref() == Some(&id) {
                app.brain.edit_form.sending = false;
                app.brain.edit_form.refused = Some(failure);
            }
        },
    }
}

pub(super) fn heard(app: &mut LiveApp, event: BrainEvent) {
    match event {
        BrainEvent::Resolved { id, result } => resolved(app, &id, result),
        BrainEvent::Replayed { id, result } => {
            if let Some((_, load)) = app.brain.reads.replay.as_mut().filter(|(at, _)| *at == id) {
                *load = Load::settle(*result);
            }
        },
        BrainEvent::Edited { id, result } => edited(app, id, result),
        _ => {},
    }
}
