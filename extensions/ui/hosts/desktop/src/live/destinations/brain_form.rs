//! The Add a fact form: the kind picked from core's declarations, the
//! subject and the kind's typed fields, entered as a candidate.

use systemprompt_harness::client::screen::brain::{BrainFailure, FactFilter};
use systemprompt_identifiers::UserId;
use systemprompt_models::brain::{EnteredFact, EnteredStatus, FactScope, SubjectKey};
use systemprompt_ui_views::brain::{
    BrainIntent, FactFieldKind, FactForm, FieldInput, FieldsForm, KindField, KindInfo,
};
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::TextEdit;

use super::super::{Effect, LiveApp};
use super::brain::BrainEffect;
use super::brain_edit::typed;
use super::brain_intents::reload_facts;
use super::brain_views_rows::kind_info;

pub(super) fn me(app: &LiveApp) -> Option<UserId> {
    app.accounts
        .active_account()
        .and_then(|a| a.user.clone())
        .filter(|user| !user.is_empty())
        .map(UserId::new)
}

pub(super) fn form_subject(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.form.get_or_insert_with(FactForm::default).subject
}

pub(super) fn form_field(app: &mut LiveApp, index: usize) -> &mut TextEdit {
    let form = app.brain.form.get_or_insert_with(FactForm::default);
    if form.fields.fields.len() <= index {
        form.fields
            .fields
            .resize_with(index + 1, FieldInput::default);
    }
    &mut form.fields.fields[index].edit
}

fn names_subject(kind: &KindInfo, field: &KindField) -> bool {
    field.kind == FactFieldKind::Entity && field.name == kind.subject
}

fn fields_of(form: &FactForm) -> FieldsForm {
    let fields = form
        .picked()
        .map(|kind| {
            kind.fields
                .iter()
                .filter(|field| !names_subject(kind, field))
                .map(|field| {
                    let mut input = FieldInput::of(field, "");
                    input.fixed = false;
                    input
                })
                .collect()
        })
        .unwrap_or_default();
    FieldsForm {
        fields,
        ..FieldsForm::default()
    }
}

fn open(app: &mut LiveApp) {
    let kinds = app
        .brain
        .reads
        .kinds
        .ready()
        .map(|k| k.iter().map(kind_info).collect())
        .unwrap_or_default();
    let kind = match &app.brain.kinds {
        Pick::Some(picked) if picked.len() == 1 => picked.first().cloned(),
        _ => None,
    };
    let mut form = FactForm {
        kinds,
        kind,
        ..FactForm::default()
    };
    form.fields = fields_of(&form);
    app.brain.form = Some(form);
}

fn submit(app: &mut LiveApp) {
    let Some(owner) = me(app) else {
        return;
    };
    let Some(form) = app.brain.form.as_mut().filter(|f| !f.fields.sending) else {
        return;
    };
    let Some(info) = form.picked().cloned() else {
        return;
    };
    let Ok(Some(kind)) = FactFilter::parse_kind(&info.id) else {
        return;
    };
    let id = form.subject.text.trim().to_owned();
    if id.is_empty() || !form.fields.ready() {
        return;
    }
    let subject = match FactFilter::parse_subject(&format!("{}:{id}", info.subject)) {
        Ok(Some(subject)) => subject,
        Ok(None) => SubjectKey::new(info.subject.clone(), id),
        Err(error) => {
            form.fields.invalid = Some(error.to_string());
            return;
        },
    };
    form.fields.invalid = None;
    form.fields.refused = None;
    form.fields.sending = true;
    let mut fields = typed(&form.fields);
    if let Some(named) = info.fields.iter().find(|f| names_subject(&info, f)) {
        fields.insert(
            named.name.clone(),
            serde_json::Value::String(subject.to_string()),
        );
    }
    let fact = EnteredFact {
        kind,
        subject,
        fields,
        scope: FactScope::User(owner),
        topics: Vec::new(),
        status: EnteredStatus::Candidate,
        observed_at: None,
    };
    app.push(Effect::Brain(BrainEffect::Enter(Box::new(fact))));
}

pub(super) fn entered(app: &mut LiveApp, result: Result<(), BrainFailure>) {
    match result {
        Ok(()) => {
            app.brain.form = None;
            reload_facts(app);
        },
        Err(failure) => {
            if let Some(form) = app.brain.form.as_mut() {
                form.fields.sending = false;
                form.fields.refused = Some(failure);
            }
        },
    }
}

pub(super) fn intent(app: &mut LiveApp, intent: BrainIntent) {
    match intent {
        BrainIntent::AddFact => open(app),
        BrainIntent::CloseForm => app.brain.form = None,
        BrainIntent::FormKind(kind) => {
            if let Some(form) = app.brain.form.as_mut() {
                form.kind = Some(kind.0);
                form.fields = fields_of(form);
            }
        },
        BrainIntent::FormFlag(name) => {
            if let Some(field) = app
                .brain
                .form
                .as_mut()
                .and_then(|f| f.fields.fields.iter_mut().find(|i| i.name == name.0))
            {
                field.flag = !field.flag;
            }
        },
        BrainIntent::SubmitFact => submit(app),
        _ => {},
    }
}
