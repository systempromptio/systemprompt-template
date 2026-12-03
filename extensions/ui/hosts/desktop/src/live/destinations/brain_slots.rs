//! The text fields the Brain page edits in the destination's state: a fact's
//! fields while editing, the graph's find field and a resolution's note.

use systemprompt_ui_views::brain::{BrainHost, FieldInput, Resolving};
use systemprompt_ui_views::components::graph::GraphState;
use systemprompt_ui_views::components::theme::rune::TextEdit;

use super::super::LiveApp;
use super::brain::intent;
use super::brain_form::{form_field, form_subject};

const fn search(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.search
}

const fn graph(app: &mut LiveApp) -> &mut GraphState {
    &mut app.brain.graph
}

pub const BRAIN_HOST: BrainHost<LiveApp> = BrainHost {
    search,
    graph,
    send: intent,
    subject: form_subject,
    field: form_field,
    edit_field,
    note: resolve_note,
    find: graph_find,
};

fn edit_field(app: &mut LiveApp, index: usize) -> &mut TextEdit {
    let form = &mut app.brain.edit_form;
    if form.fields.len() <= index {
        form.fields.resize_with(index + 1, FieldInput::default);
    }
    &mut form.fields[index].edit
}

const fn graph_find(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.brain.find
}

fn resolve_note(app: &mut LiveApp) -> &mut TextEdit {
    &mut app
        .brain
        .resolving
        .get_or_insert_with(Resolving::default)
        .note
}
