//! Knowledge as the Brain opens it.
//!
//! The Drive's folder levels read as knowledge folders (one document per
//! language), each level read once while it is open, the document for the app's
//! language read through the Drive's preview and kept, and the folder's access
//! changed in the Drive's own share panel by opening the document there.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_screens::build::drive::DriveFailure;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, KeyEvent};
use systemprompt_ui_views::drive::knowledge::{
    KnowledgeBody, KnowledgeHost, KnowledgeIntent, KnowledgeListing, KnowledgeRead, KnowledgeStore,
    ListedDocument, ListedFolder, knowledge_bindings_in, knowledge_page,
};
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::frame::{SizeClass, page_key};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp, work};
use super::drive::{DriveEffect, DriveProblem, OpenDocument, PreviewRead, words};
use super::drive_levels::Levels;

pub const KNOWLEDGE_HOST: KnowledgeHost<LiveApp> = KnowledgeHost { send: intent };

fn listing(levels: &Levels) -> KnowledgeListing {
    let mut folders: Vec<ListedFolder> = levels
        .folders
        .values()
        .flatten()
        .map(|f| ListedFolder {
            id: f.id.to_string(),
            parent: f.parent_id.as_ref().map(ToString::to_string),
            name: f.name.clone(),
        })
        .collect();
    folders.sort_by(|a, b| a.id.cmp(&b.id));
    folders.dedup_by(|b, a| a.id == b.id);
    let mut documents: Vec<ListedDocument> = levels
        .documents
        .values()
        .flatten()
        .map(|d| ListedDocument {
            id: d.id.to_string(),
            folder: d.folder_id.as_ref().map(ToString::to_string),
            name: d.name.clone(),
            access: d.my_access.clone(),
        })
        .collect();
    documents.sort_by(|a, b| a.id.cmp(&b.id));
    documents.dedup_by(|b, a| a.id == b.id);
    KnowledgeListing { folders, documents }
}

const fn refused(problem: DriveProblem) -> bool {
    matches!(
        problem,
        DriveProblem::Failed(DriveFailure::Forbidden | DriveFailure::PersonOnly)
    )
}

fn body_of(read: &PreviewRead) -> KnowledgeBody {
    match &read.text {
        Ok(text) => KnowledgeBody::Markdown {
            source: text.markdown.clone(),
            truncated: text.truncated,
        },
        Err(problem) if refused(*problem) => KnowledgeBody::Denied,
        Err(problem) => KnowledgeBody::Failed {
            cause: words(*problem).to_owned(),
        },
    }
}

fn read(app: &LiveApp) -> KnowledgeRead {
    if app.drive.levels.folders.contains_key(&None) {
        return KnowledgeRead::Ready;
    }
    match app.drive.problem {
        Some(problem) if refused(problem) => KnowledgeRead::Denied,
        Some(problem) => KnowledgeRead::Failed {
            cause: words(problem).to_owned(),
        },
        None => KnowledgeRead::Loading,
    }
}

// Why: called after every Drive answer and on opening, so each folder level
// the listing names is read once, the nodes follow the levels, and a document
// the preview has read is kept for the next time its node opens.
pub fn follow(app: &mut LiveApp) {
    let Some(store) = app.brain.knowledge.as_mut() else {
        return;
    };
    let levels = &app.drive.levels;
    let ask: Vec<_> = levels
        .folders
        .values()
        .flatten()
        .filter(|f| !levels.loaded(&f.id))
        .map(|f| f.id.clone())
        .filter(|id| store.ask(id.as_ref()))
        .collect();
    store.refresh(listing(levels));
    let held = app.drive.open.as_ref().and_then(|open| {
        open.read
            .as_ref()
            .map(|read| (RowRef(open.id.to_string()), body_of(read)))
    });
    if let (Some((id, body)), Some(store)) = (held, app.brain.knowledge.as_mut()) {
        store.settle(&id, body);
    }
    for id in ask {
        app.push(Effect::Drive(DriveEffect::Level(id)));
    }
}

pub fn open(app: &mut LiveApp) {
    app.brain
        .knowledge
        .get_or_insert_with(KnowledgeStore::default);
    app.push(Effect::Drive(DriveEffect::Folders));
    follow(app);
}

fn read_document(app: &mut LiveApp) {
    let Some(store) = app.brain.knowledge.as_ref() else {
        return;
    };
    let Some(picked) = store.open(app.locale) else {
        return;
    };
    let doc = picked.document.id.clone();
    let name = picked.document.name.clone();
    if !store.needs(&doc) {
        return;
    }
    let Ok(id) = DocumentId::try_new(doc.0) else {
        return;
    };
    app.drive.open = Some(OpenDocument {
        id: id.clone(),
        name,
        read: None,
    });
    app.push(Effect::Drive(DriveEffect::Preview(id)));
}

fn manage(app: &mut LiveApp, doc: &RowRef) {
    let title = app
        .brain
        .knowledge
        .as_ref()
        .and_then(|s| {
            s.nodes()
                .iter()
                .flat_map(|n| n.documents.iter())
                .find(|d| d.id == *doc)
                .map(|d| d.name.clone())
        })
        .unwrap_or_default();
    work::work(
        app,
        WorkIntent::Open(WorkSubject::Document {
            id: doc.0.clone(),
            title,
        }),
    );
}

pub fn key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    app.brain.knowledge.is_some() && page_key(app, ev, &knowledge_bindings_in(app.locale), intent)
}

pub fn intent(app: &mut LiveApp, intent: KnowledgeIntent) {
    tracing::debug!(surface = "knowledge", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        KnowledgeIntent::Back => app.brain.knowledge = None,
        KnowledgeIntent::OpenNode(id) => {
            if app.brain.knowledge.as_mut().is_some_and(|s| s.select(&id)) {
                read_document(app);
            }
        },
        KnowledgeIntent::CloseNode => {
            if let Some(store) = app.brain.knowledge.as_mut() {
                store.close();
            }
        },
        KnowledgeIntent::Retry => {
            if let Some(store) = app.brain.knowledge.as_mut() {
                store.forget();
            }
            app.drive.problem = None;
            app.push(Effect::Drive(DriveEffect::Folders));
            follow(app);
            read_document(app);
        },
        KnowledgeIntent::ManageAccess(doc) => manage(app, &doc),
    }
}

#[must_use]
pub fn drawn(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    let store = app.brain.knowledge.as_ref()?;
    let live = app.drive.open.as_ref().map(|open| {
        let body = open.read.as_ref().map_or(KnowledgeBody::Loading, body_of);
        (RowRef(open.id.to_string()), body)
    });
    let page = store.page(read(app), app.locale, live);
    Some(knowledge_page(t, &page, KNOWLEDGE_HOST, size))
}
