//! The tree's intents carried out: walking and opening rows, a document or
//! folder created, a rename, a move by drag, the trash and its restore, each
//! drawn at once and put back with its failure named when it is refused.

use systemprompt_identifiers::KnowledgeDocumentId;
use systemprompt_models::knowledge::exchange::{KnowledgeCreate, KnowledgeTree};
use systemprompt_models::knowledge::{
    KnowledgeDocumentMove, KnowledgeVariantWrite, NewKnowledgeDocument, RagMode,
};
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::knowledge::tree::{
    DocTreeIntent, TrashedDocument, dropped, focus_after,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::effect::{KnowledgeCall, KnowledgeEffect, KnowledgeProblem};
use super::events::toast;
use super::tree::doc_tree;
use super::words::KnowledgeHostWords as W;
use super::{TreeChange, TreePending, document};

pub(super) fn send(app: &mut LiveApp, call: KnowledgeCall) {
    app.push(Effect::Knowledge(KnowledgeEffect::Call(call)));
}

pub fn read_tree(app: &mut LiveApp) {
    send(app, KnowledgeCall::Tree);
}

fn is_space(app: &LiveApp, row: &RowRef) -> bool {
    app.knowledge.space(&row.0).is_some()
}

fn expand(app: &mut LiveApp, row: RowRef) {
    let k = &mut app.knowledge;
    if !k.opened.contains(&row) {
        k.opened.push(row.clone());
    }
    if !k.expanded.contains(&row) {
        k.expanded.push(row);
    }
}

fn change(app: &mut LiveApp, document: &str, pending: TreePending) -> u64 {
    let ticket = app.knowledge.ticket();
    app.knowledge.changes.push(TreeChange {
        ticket,
        document: document.to_owned(),
        pending,
        settled: false,
    });
    ticket
}

fn create(app: &mut LiveApp, row: &RowRef, folder: bool) {
    let (space, parent) = match app.knowledge.entry(&row.0) {
        Some((s, e)) => (s.space.clone(), Some(e.document.id.clone())),
        None => match app.knowledge.space(&row.0) {
            Some(s) => (s.space.clone(), None),
            None => return,
        },
    };
    let title = if folder { W::NewFolder } else { W::Untitled };
    let slug = format!("doc-{}", uuid::Uuid::new_v4().simple());
    let create = KnowledgeCreate {
        document: NewKnowledgeDocument {
            space: space.id,
            parent,
            position: None,
            slug,
            icon: None,
            rag_mode: RagMode::Default,
        },
        lang: space.default_lang,
        variant: KnowledgeVariantWrite {
            title: title.text(app.locale).to_owned(),
            description: String::new(),
            body: String::new(),
            front_matter: serde_json::Map::new(),
            properties: std::collections::BTreeMap::new(),
        },
    };
    expand(app, row.clone());
    let ticket = app.knowledge.ticket();
    app.knowledge.creating = Some(ticket);
    send(
        app,
        KnowledgeCall::Create {
            ticket,
            create: Box::new(create),
        },
    );
}

fn start_rename(app: &mut LiveApp, row: RowRef) {
    let Some((_, entry)) = app.knowledge.entry(&row.0) else {
        return;
    };
    let title = entry.title.clone();
    app.knowledge.rename.text = title;
    app.knowledge.renaming = Some(row);
}

fn save_rename(app: &mut LiveApp) {
    let Some(row) = app.knowledge.renaming.take() else {
        return;
    };
    let title = app.knowledge.rename.text.trim().to_owned();
    let Some((_, entry)) = app.knowledge.entry(&row.0) else {
        return;
    };
    if title.is_empty() || title == entry.title {
        return;
    }
    let (document, lang) = (entry.document.id.clone(), entry.lang.clone());
    let ticket = change(app, &row.0, TreePending::Title(title.clone()));
    send(
        app,
        KnowledgeCall::Rename {
            ticket,
            document,
            lang,
            title,
        },
    );
}

fn trash(app: &mut LiveApp, row: &RowRef) {
    let Some((_, entry)) = app.knowledge.entry(&row.0) else {
        return;
    };
    let document = entry.document.id.clone();
    let ticket = change(app, &row.0, TreePending::Trashed);
    send(app, KnowledgeCall::Trash { ticket, document });
}

fn restore(app: &mut LiveApp, row: &RowRef) {
    let Ok(document) = KnowledgeDocumentId::try_new(row.0.clone()) else {
        return;
    };
    let ticket = change(app, &row.0, TreePending::Restored);
    send(app, KnowledgeCall::Restore { ticket, document });
}

// Why: the drag list's indices are the active space's lines; the views
// turn them into where the document lands.
pub fn moved(app: &mut LiveApp, from: usize, to: usize) {
    let view = doc_tree(&app.knowledge, app.locale);
    let Some(m) = dropped(&view, from, to) else {
        return;
    };
    let Ok(document) = KnowledgeDocumentId::try_new(m.document.0.clone()) else {
        return;
    };
    let parent = m.parent.as_ref().map(|p| p.0.clone());
    let to = KnowledgeDocumentMove {
        parent: parent
            .as_ref()
            .and_then(|p| KnowledgeDocumentId::try_new(p.clone()).ok()),
        position: i32::try_from(m.index).ok(),
    };
    let ticket = change(
        app,
        &m.document.0,
        TreePending::Moved {
            parent,
            index: m.index,
        },
    );
    send(
        app,
        KnowledgeCall::Move {
            ticket,
            document,
            to,
        },
    );
}

fn open_row(app: &mut LiveApp, row: RowRef) {
    if is_space(app, &row) {
        if app.knowledge.expanded.contains(&row) {
            app.knowledge.expanded.retain(|r| r != &row);
        } else {
            expand(app, row);
        }
        return;
    }
    if super::guard::clear_to_leave(app, super::Leave::Document(row.0.clone())) {
        super::guard::go(app, super::Leave::Document(row.0));
    }
}

pub fn tree_intent(app: &mut LiveApp, intent: DocTreeIntent) {
    match intent {
        DocTreeIntent::Open(row) => open_row(app, row),
        DocTreeIntent::Focus(row) => app.knowledge.focus = Some(row),
        DocTreeIntent::Expand(row) => expand(app, row),
        DocTreeIntent::Collapse(row) => app.knowledge.expanded.retain(|r| r != &row),
        walk @ (DocTreeIntent::FocusNext
        | DocTreeIntent::FocusPrevious
        | DocTreeIntent::FocusFirst
        | DocTreeIntent::FocusLast) => {
            let view = doc_tree(&app.knowledge, app.locale);
            app.knowledge.focus = focus_after(&view, &walk);
        },
        DocTreeIntent::NewDocument(row) => create(app, &row, false),
        DocTreeIntent::NewFolder(row) => create(app, &row, true),
        DocTreeIntent::Rename(row) => start_rename(app, row),
        DocTreeIntent::SaveRename => save_rename(app),
        DocTreeIntent::CancelRename => app.knowledge.renaming = None,
        DocTreeIntent::Trash(row) => trash(app, &row),
        DocTreeIntent::Restore(row) => restore(app, &row),
        DocTreeIntent::ToggleTrash => app.knowledge.trash.open = !app.knowledge.trash.open,
        DocTreeIntent::Retry | DocTreeIntent::RetryChildren(_) => read_tree(app),
    }
}

pub(super) fn on_tree(app: &mut LiveApp, result: Result<Box<KnowledgeTree>, KnowledgeProblem>) {
    let k = &mut app.knowledge;
    match result {
        Ok(tree) => {
            let first = k.wire.is_none();
            k.changes.retain(|c| !c.settled);
            k.wire = Some(*tree);
            k.problem = None;
            if first {
                let spaces: Vec<RowRef> = k
                    .wire
                    .iter()
                    .flat_map(|w| &w.spaces)
                    .map(|s| RowRef(s.space.id.as_str().to_owned()))
                    .collect();
                k.expanded.extend(spaces);
            }
        },
        Err(problem) => k.problem = Some(problem),
    }
}

fn shelve(app: &mut LiveApp, document: &str) {
    let Some((space, entry)) = app.knowledge.entry(document) else {
        return;
    };
    let item = TrashedDocument {
        id: RowRef(document.to_owned()),
        title: entry.title.clone(),
        space: space.space.name.clone(),
        can_restore: true,
    };
    app.knowledge.trash.items.retain(|t| t.id.0 != document);
    app.knowledge.trash.items.push(item);
    if app
        .knowledge
        .doc
        .id
        .as_ref()
        .is_some_and(|id| id.as_str() == document)
    {
        app.knowledge.doc = document::DocDesk::default();
    }
}

pub(super) fn on_changed(app: &mut LiveApp, ticket: u64, result: Result<(), KnowledgeProblem>) {
    let Some(at) = app
        .knowledge
        .changes
        .iter()
        .position(|c| c.ticket == ticket)
    else {
        return;
    };
    match result {
        Ok(()) => {
            let done = app.knowledge.changes[at].clone();
            app.knowledge.changes[at].settled = true;
            match done.pending {
                TreePending::Trashed => shelve(app, &done.document),
                TreePending::Restored => {
                    app.knowledge
                        .trash
                        .items
                        .retain(|t| t.id.0 != done.document);
                },
                TreePending::Title(_) | TreePending::Moved { .. } => {},
            }
        },
        Err(problem) => {
            app.knowledge.changes.remove(at);
            toast(app, W::NotChanged, problem);
        },
    }
    read_tree(app);
}
