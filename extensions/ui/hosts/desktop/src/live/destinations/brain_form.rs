//! The Add a fact form's intents and the entered fact sent to the service.

use systemprompt_harness::client::screen::brain::{BrainFailure, FactFilter};
use systemprompt_identifiers::UserId;
use systemprompt_models::brain::{EnteredFact, EnteredStatus, FactScope};
use systemprompt_ui_views::brain::{BrainIntent, FactForm};
use systemprompt_ui_views::components::multiselect::Pick;
use systemprompt_ui_views::components::theme::rune::TextEdit;

use super::super::{Effect, LiveApp};
use super::brain::BrainEffect;
use super::brain_intents::reload_facts;

const STATEMENT_FIELD: &str = "statement";

fn me(app: &LiveApp) -> UserId {
    let user = app
        .accounts
        .active_account()
        .and_then(|a| a.user.clone())
        .unwrap_or_default();
    UserId::new(user)
}

pub fn form_subject(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.form.get_or_insert_with(FactForm::default).subject
}

pub fn form_statement(app: &mut LiveApp) -> &mut TextEdit {
    &mut app
        .brain
        .form
        .get_or_insert_with(FactForm::default)
        .statement
}

fn open(app: &mut LiveApp) {
    let mut kinds: Vec<String> = app
        .brain
        .listing
        .facts
        .ready()
        .into_iter()
        .flatten()
        .map(|f| f.kind.as_str().to_owned())
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    let kind = match &app.brain.kinds {
        Pick::Some(picked) if picked.len() == 1 => picked.first().cloned(),
        _ => None,
    };
    app.brain.form = Some(FactForm {
        kinds,
        kind,
        ..FactForm::default()
    });
}

fn submit(app: &mut LiveApp) {
    let scope = FactScope::User(me(app));
    let Some(form) = app.brain.form.as_mut().filter(|f| !f.sending) else {
        return;
    };
    let Some(Ok(Some(kind))) = form.kind.as_deref().map(FactFilter::parse_kind) else {
        return;
    };
    let statement = form.statement.text.trim().to_owned();
    if statement.is_empty() {
        return;
    }
    let subject = match FactFilter::parse_subject(form.subject.text.trim()) {
        Ok(Some(subject)) => subject,
        Ok(None) => return,
        Err(error) => {
            form.invalid = Some(error.to_string());
            return;
        },
    };
    form.invalid = None;
    form.refused = None;
    form.sending = true;
    let mut fields = serde_json::Map::new();
    fields.insert(
        STATEMENT_FIELD.to_owned(),
        serde_json::Value::String(statement),
    );
    let fact = EnteredFact {
        kind,
        subject,
        fields,
        scope,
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
                form.sending = false;
                form.refused = Some(failure);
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
            }
        },
        BrainIntent::SubmitFact => submit(app),
        _ => {},
    }
}
