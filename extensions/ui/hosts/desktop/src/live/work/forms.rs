//! The artifact's presses: a form submitted to the open session as a message
//! of its own, its values carried as core's typed form submission, and a
//! table copied as tab-separated lines.

use systemprompt_harness::client::screen::composer::Submission;
use systemprompt_models::session::run::Delivery;
use systemprompt_ui_views::artifact::{ArtifactBody, ArtifactIntent, Cell, submission};
use systemprompt_ui_views::frame::work::WorkSubject;

use super::super::effect::Outgoing;
use super::super::{Effect, LiveApp};
use super::{WorkEffect, convert, follow, strings};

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

fn submit(app: &mut LiveApp) {
    let Some(WorkSubject::Artifact { id, .. }) = app.work.pane.current().cloned() else {
        return;
    };
    let Some(view) = app.work.artifacts.get(&id).cloned() else {
        return;
    };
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
    let draft = app.work.draft_mut(&id);
    let Some(form) = submission(&view, draft) else {
        return;
    };
    draft.set_submitting(true);
    let outgoing = Outgoing {
        submission: Submission::form(convert::form_submission(&form), Delivery::default()),
        model: app.model.clone(),
        effort: None,
    };
    app.push(Effect::Work(WorkEffect::SubmitForm {
        artifact: id,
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
    let mut lines = vec![
        columns
            .iter()
            .map(|c| c.label.as_str())
            .collect::<Vec<_>>()
            .join("\t"),
    ];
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
        ArtifactIntent::Submit => submit(app),
        ArtifactIntent::CopyTable => {
            if let Some(text) = table_text(app) {
                app.push(Effect::Copy(text));
            }
        },
    }
    follow(app);
}
