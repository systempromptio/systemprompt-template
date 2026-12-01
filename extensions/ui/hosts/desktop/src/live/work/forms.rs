//! The artifact's presses: a form submitted to the open session as a message
//! of its own, and a table copied as tab-separated lines.

use systemprompt_engine::run::Delivery;
use systemprompt_harness::client::screen::composer::Submission;
use systemprompt_ui_views::artifact::{ArtifactBody, ArtifactIntent, Cell, FormSubmission};
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::effect::Outgoing;
use super::super::{Effect, LiveApp};
use super::{WorkEffect, follow, strings};

fn shown(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) if text.trim().is_empty() => strings::EMPTY_VALUE.to_owned(),
        Cell::Text(text) => text.clone(),
        Cell::Number(n) => n.to_string(),
        Cell::Bool(true) => strings::YES.to_owned(),
        Cell::Bool(false) => strings::NO.to_owned(),
        Cell::Empty => strings::EMPTY_VALUE.to_owned(),
    }
}

// Why: the prompt carries text and files only, so a submission goes as a
// readable line per field, labelled as the form labels it and naming the
// artifact and the version it answers.
#[must_use]
pub fn form_text(app: &LiveApp, submission: &FormSubmission) -> String {
    let held = app.work.artifacts.get(&submission.artifact_id);
    let title = held.map_or(submission.artifact_id.as_str(), |view| view.title.as_str());
    let label = |key: &str| {
        held.and_then(|view| match &view.body {
            ArtifactBody::Form { fields, .. } => fields.iter().find(|f| f.key == key).map(|f| f.label.clone()),
            _ => None,
        })
        .unwrap_or_else(|| key.to_owned())
    };
    let mut lines = vec![strings::form_heading(title, &submission.artifact_id, submission.version)];
    lines.extend(submission.values.iter().map(|v| strings::form_line(&label(&v.key), &shown(&v.value))));
    lines.join("\n")
}

fn submit(app: &mut LiveApp, submission: &FormSubmission) {
    let Some(session) = app.current().cloned() else {
        return;
    };
    let directory = app
        .open
        .as_ref()
        .and_then(|o| o.session.as_ref())
        .map(|s| s.directory.clone())
        .or_else(|| app.project.clone());
    let Some(directory) = directory else {
        app.push(Effect::ChooseProject);
        return;
    };
    let draft = app.work.draft_mut(&submission.artifact_id);
    if draft.submitting() {
        return;
    }
    draft.set_submitting(true);
    let outgoing = Outgoing {
        submission: Submission::text(form_text(app, submission), Delivery::default()),
        model: app.model.clone(),
    };
    app.push(Effect::Work(WorkEffect::SubmitForm {
        artifact: submission.artifact_id.clone(),
        session,
        directory,
        outgoing,
    }));
}

// Why: the table as tab-separated lines, its headings first, which pastes
// into a spreadsheet as cells.
fn table_text(app: &LiveApp) -> Option<String> {
    let Some(WorkSubject::Artifact { id, .. }) = app.work.pane.current() else {
        return None;
    };
    let ArtifactBody::Table { columns, rows } = &app.work.artifacts.get(id)?.body else {
        return None;
    };
    let mut lines = vec![columns.iter().map(|c| c.label.as_str()).collect::<Vec<_>>().join("\t")];
    lines.extend(rows.iter().map(|row| {
        row.iter()
            .map(|cell| match cell {
                Cell::Empty => String::new(),
                other => shown(other),
            })
            .collect::<Vec<_>>()
            .join("\t")
    }));
    Some(lines.join("\n"))
}

pub fn artifact(app: &mut LiveApp, intent: ArtifactIntent) {
    tracing::debug!(surface = "artifact", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        ArtifactIntent::Submit(submission) => submit(app, &submission),
        ArtifactIntent::CopyTable => {
            if let Some(text) = table_text(app) {
                app.push(Effect::Copy(text));
            }
        },
        // Why: the form writes the field into the draft it borrows; the
        // host keeps nothing more of an edit.
        ArtifactIntent::EditField { .. } => {},
    }
    follow(app);
}
