//! The two requests that reach past the store: a prompt action sent as a
//! plain chat message, and a pin saved in the chat's kept record.

use systemprompt_harness::client::screen::composer::Submission;
use systemprompt_models::session::run::Delivery;
use systemprompt_ui_sections::row::RowRef;

use super::super::super::effect::Outgoing;
use super::super::super::{Effect, LiveApp};
use super::requests::{save, session_id};

pub(super) fn prompt(app: &mut LiveApp, text: String) {
    let Some(open) = app.open.as_ref() else {
        return;
    };
    let id = open.id.clone();
    let directory = open
        .session
        .as_ref()
        .map(|s| s.directory.clone())
        .or_else(|| app.project.clone());
    let Some(directory) = directory else {
        app.push(Effect::ChooseProject);
        return;
    };
    let outgoing = Outgoing {
        submission: Submission::text(text, Delivery::default()),
        model: app.model.clone(),
        effort: None,
    };
    app.push(Effect::Send {
        id,
        directory,
        outgoing,
    });
}

pub(super) fn pin(app: &mut LiveApp, id: &RowRef, pinned: bool) {
    let document = app
        .transcript
        .artifacts
        .get(id)
        .and_then(|a| a.look.kept.document().map(str::to_owned));
    let (Some(session), Some(document)) = (session_id(app), document) else {
        return;
    };
    if app
        .kept
        .book
        .chat_mut(&session)
        .set_pinned(&document, pinned)
    {
        save(app);
    }
}
