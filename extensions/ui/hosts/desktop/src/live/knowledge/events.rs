//! How Brain takes in what the knowledge base answers, and the toast that
//! names a refused change.

use std::time::{SystemTime, UNIX_EPOCH};

use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::toast::ToastSpec;
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::access_intents::{on_access, on_people};
use super::console::{on_console, on_space_created};
use super::document::{DocDesk, on_read};
use super::document_intents::{on_conflict, on_saved};
use super::effect::{KnowledgeEvent, KnowledgeProblem};
use super::files::{add_files, on_uploaded};
use super::follow::on_follow;
use super::search::{on_answered, on_searched};
use super::stream::{on_progress, on_streamed};
use super::tree_intents::{on_changed, on_tree, read_tree};
use super::words::KnowledgeHostWords as W;

pub(super) fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

pub(super) fn toast(app: &mut LiveApp, title: W, problem: KnowledgeProblem) {
    let locale = app.locale;
    let spec =
        ToastSpec::new(Tone::Warning, title.text(locale)).description(problem.words().text(locale));
    app.toast_at(spec, None, now_s());
}

fn created(
    app: &mut LiveApp,
    ticket: u64,
    result: Result<
        Box<systemprompt_models::knowledge::exchange::KnowledgeDocumentRead>,
        KnowledgeProblem,
    >,
) {
    if app.knowledge.creating != Some(ticket) {
        return;
    }
    app.knowledge.creating = None;
    match result {
        Ok(read) => {
            let id = read.document.id.as_str().to_owned();
            let title = read.variant.title.clone();
            let mut doc = DocDesk {
                id: Some(read.document.id.clone()),
                read: Some(*read),
                ..DocDesk::default()
            };
            doc.reset(app.locale);
            app.knowledge.doc = doc;
            app.knowledge.doc.load =
                systemprompt_ui_views::knowledge::document::KnowledgeLoad::Ready;
            app.knowledge.rename.text = title;
            app.knowledge.renaming = Some(RowRef(id.clone()));
            app.knowledge.focus = Some(RowRef(id));
            read_tree(app);
        },
        Err(problem) => toast(app, W::NotCreated, problem),
    }
}

pub fn on_event(app: &mut LiveApp, event: KnowledgeEvent) {
    match event {
        KnowledgeEvent::Tree(result) => on_tree(app, result),
        KnowledgeEvent::Created { ticket, result } => created(app, ticket, result),
        KnowledgeEvent::Changed { ticket, result } => on_changed(app, ticket, result),
        KnowledgeEvent::Read { document, result } => on_read(app, &document, result),
        KnowledgeEvent::Saved { document, result } => on_saved(app, &document, result),
        KnowledgeEvent::Conflict {
            document,
            current,
            theirs,
        } => on_conflict(app, &document, current, theirs.as_deref()),
        KnowledgeEvent::Access {
            target,
            changed,
            result,
        } => on_access(app, &target, changed, result),
        KnowledgeEvent::People(result) => on_people(app, result),
        KnowledgeEvent::Searched(result) => on_searched(app, result),
        KnowledgeEvent::Answered(result) => on_answered(app, result),
        KnowledgeEvent::Uploaded { document, result } => on_uploaded(app, &document, result),
        KnowledgeEvent::Progress {
            ticket,
            received,
            total,
        } => on_progress(app, ticket, received, total),
        KnowledgeEvent::Streamed { ticket, result } => on_streamed(app, ticket, &result),
        KnowledgeEvent::Console(result) => on_console(app, result),
        KnowledgeEvent::SpaceCreated(result) => on_space_created(app, result.map(|_| ())),
        KnowledgeEvent::FollowDue(round) => on_follow(app, round),
        KnowledgeEvent::FilesChosen(paths) => add_files(app, paths),
    }
}
