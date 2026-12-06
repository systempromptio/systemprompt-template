//! Ask the agent about a document: the chat the person is in, or a new one
//! when none is open, comes forward with the document referenced in its
//! draft by name and link, as the person would paste it. Nothing is sent;
//! the person finishes the question.

use systemprompt_harness::client::screen::drive::web_link;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::{Effect, LiveApp, intents};

pub(crate) fn ask_row(app: &mut LiveApp, row: &RowRef) {
    let name = app
        .drive
        .section
        .entry(row)
        .map_or_else(|| row.0.clone(), |entry| entry.name.clone());
    ask(app, &row.0, &name);
}

pub(crate) fn ask_open(app: &mut LiveApp) {
    let Some((id, name)) = app
        .drive
        .open
        .as_ref()
        .map(|o| (o.id.to_string(), o.name.clone()))
    else {
        return;
    };
    ask(app, &id, &name);
}

// Why: the reference the draft carries; without an account the link has no
// address, so the name alone is put.
fn reference(app: &LiveApp, id: &str, name: &str) -> String {
    let link = DocumentId::try_new(id.to_owned())
        .ok()
        .zip(app.accounts.active_account())
        .map(|(id, account)| web_link(&account.url, Some(&id)));
    link.map_or_else(|| name.to_owned(), |link| format!("[{name}]({link})"))
}

fn ask(app: &mut LiveApp, id: &str, name: &str) {
    let reference = reference(app, id, name);
    match app.current().cloned() {
        Some(session) => intents::frame(app, FrameIntent::SelectSession(session)),
        None => intents::frame(app, FrameIntent::NewSession),
    }
    let held = app.composer.draft.text.trim_end().to_owned();
    let text = if held.is_empty() {
        format!("{reference} ")
    } else {
        format!("{held}\n{reference} ")
    };
    app.composer.draft = TextEdit::new(text);
    app.push(Effect::FocusInput);
}
