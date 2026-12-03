//! Brain's page in the centre: the search over the tree on one side, the
//! open document beside it with its access and file buttons, and the access
//! panel beside that while it is open; stacked one above the other when the
//! window is narrow. Files dropped on the document are added to it.

use std::path::PathBuf;

use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::editor::{BlockEditor, EditorLens};
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::mention_field::Person;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, Tx, col, row};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::access::{
    KnowledgeAccessFields, KnowledgeAccessHost, knowledge_access,
};
use systemprompt_ui_views::knowledge::document::{
    KnowledgeDocumentHost, KnowledgeDocumentParts, knowledge_document,
};
use systemprompt_ui_views::knowledge::search::{DocSearchHost, knowledge_search};
use systemprompt_ui_views::knowledge::tree::{DocTreeHost, DocTreeInput, knowledge_tree};

use super::super::LiveApp;
use super::access::access_view;
use super::access_intents::{access_intent, add_field, toggle_access};
use super::console_view::{console, console_entry, download_row};
use super::document_intents::{document_intent, language_intent, modes_intent};
use super::document_view::document_page;
use super::files::{add_files, choose_files};
use super::search::{search_intent, search_page};
use super::tree::doc_tree;
use super::tree_intents::{moved, tree_intent};
use super::words::KnowledgeHostWords as W;

const fn drag(app: &mut LiveApp) -> &mut DragState {
    &mut app.knowledge.drag
}

const fn rename(app: &mut LiveApp, _: usize) -> &mut TextEdit {
    &mut app.knowledge.rename
}

const fn query(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.knowledge.search.query
}

const fn title(app: &mut LiveApp) -> &mut TextEdit {
    &mut app.knowledge.doc.title
}

fn field<'a>(app: &'a mut LiveApp, name: &str) -> &'a mut TextEdit {
    let doc = &mut app.knowledge.doc;
    if doc.mode == systemprompt_ui_views::knowledge::modes::KnowledgeMode::Edit {
        doc.save = systemprompt_ui_views::knowledge::document::DocumentSave::Dirty;
    }
    doc.fields.entry(name.to_owned()).or_default()
}

const fn editor_read(app: &LiveApp) -> &BlockEditor {
    &app.knowledge.doc.editor
}

fn editor_write(app: &mut LiveApp) -> &mut BlockEditor {
    app.knowledge.doc.drain();
    &mut app.knowledge.doc.editor
}

const TREE: DocTreeHost<LiveApp> = DocTreeHost {
    send: tree_intent,
    drag,
    moved,
    rename,
};

const SEARCH: DocSearchHost<LiveApp> = DocSearchHost {
    send: search_intent,
    query,
};

const DOCUMENT: KnowledgeDocumentHost<LiveApp> = KnowledgeDocumentHost {
    send: document_intent,
    modes: modes_intent,
    language: language_intent,
    title,
    field,
    editor: EditorLens {
        read: editor_read,
        write: editor_write,
    },
};

const ACCESS: KnowledgeAccessHost<LiveApp> = KnowledgeAccessHost {
    add: add_field,
    send: access_intent,
};

fn side(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let tree = doc_tree(&app.knowledge, app.locale);
    let input = DocTreeInput {
        rename: &app.knowledge.rename,
        drag: &app.knowledge.drag,
        reduced_motion: false,
    };
    let search = search_page(&app.knowledge, app.locale);
    col()
        .key("knowledge-side")
        .w_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.md)
        .children(console_entry(app, t))
        .child(knowledge_search(
            t,
            &search,
            &app.knowledge.search.query,
            SEARCH,
            size,
        ))
        .child(knowledge_tree(t, (&tree, &input), TREE, size, layer))
}

fn tools(app: &LiveApp, t: &'static Tokens) -> El {
    let l = app.locale;
    let open = app.knowledge.access.open;
    let access = ButtonProps::new(
        "knowledge-access-toggle",
        if open { W::CloseAccess } else { W::Access }.text(l),
    )
    .kind(ButtonKind::Secondary)
    .view(t, |s: &mut LiveApp| toggle_access(s));
    let upload = ButtonProps::new("knowledge-add-file", W::AddFile.text(l))
        .kind(ButtonKind::Ghost)
        .view(t, |s: &mut LiveApp| choose_files(s));
    row()
        .key("knowledge-tools")
        .gap(t.layout.space.sm)
        .flex_wrap()
        .child(access)
        .child(upload)
}

fn document(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    if app.knowledge.console.open {
        return console(app, t, size);
    }
    let page = document_page(&app.knowledge, app.locale);
    let parts = KnowledgeDocumentParts {
        editor: &app.knowledge.doc.editor,
        title: &app.knowledge.doc.title,
        fields: &app.knowledge.doc.fields,
        size,
    };
    col()
        .key("knowledge-page-document")
        .w_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm)
        .children(app.knowledge.doc.id.is_some().then(|| tools(app, t)))
        .children(download_row(app, t, size))
        .child(knowledge_document(t, &page, parts, DOCUMENT, layer))
        .on_drop_files(|app: &mut LiveApp, files: &[PathBuf], _: &mut Tx| {
            add_files(app, files.to_vec());
        })
}

fn access(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let view = access_view(&app.knowledge, app.locale);
    let found: Vec<Person> = app.knowledge.access.found();
    let fields = KnowledgeAccessFields {
        add: &app.knowledge.access.add,
        found: &found,
        size,
    };
    knowledge_access(t, &view, fields, ACCESS, layer)
}

pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    let left = side(app, t, size, layer);
    let doc = document(app, t, size, layer);
    let panel = app
        .knowledge
        .access
        .open
        .then(|| access(app, t, size, layer));
    if size.is_compact() {
        return col()
            .key("knowledge-page")
            .w_full()
            .gap(t.layout.space.md)
            .child(left)
            .child(doc)
            .children(panel);
    }
    row()
        .key("knowledge-page")
        .w_full()
        .h_full()
        .gap(t.layout.space.lg)
        .child(left.grow(1.0).shrink().min_w(t.layout.space.none))
        .child(doc.grow(2.0).shrink().min_w(t.layout.space.none))
        .children(panel.map(|p| p.grow(1.0).shrink().min_w(t.layout.space.none)))
}

// Why: the centre's whole-page destinations: Brain while it shows, else
// Scheduled.
pub fn centre_page(app: &LiveApp, t: &'static Tokens, size: SizeClass, layer: &mut Vec<El>) -> El {
    if super::is_open(app) {
        page(app, t, size, layer)
    } else {
        super::super::scheduled::page(app, t, size, layer)
    }
}
