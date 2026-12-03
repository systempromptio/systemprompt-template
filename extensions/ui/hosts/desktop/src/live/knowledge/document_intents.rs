//! The document page's intents carried out: the property editors, the
//! modes, the language switch and create-from, the save with its conflict
//! choice and the discard, and the files opened, chosen or dropped.

use systemprompt_identifiers::KnowledgeDocumentId;
use systemprompt_models::knowledge::exchange::KnowledgeSave;
use systemprompt_models::knowledge::{KnowledgeRevision, KnowledgeVariant, KnowledgeVariantWrite};
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::knowledge::document::{
    DocumentRevision, DocumentSave, KnowledgeDocumentIntent as I, split_pick,
};
use systemprompt_ui_views::knowledge::language::KnowledgeLanguageIntent;
use systemprompt_ui_views::knowledge::modes::{KnowledgeMode, KnowledgeModesIntent};

use super::super::LiveApp;
use super::document::{ago, open};
use super::effect::{KnowledgeCall, KnowledgeProblem};
use super::events::toast;
use super::properties::{apply_words, choose, toggle_flag, toggle_tag};
use super::tree_intents::{read_tree, send};
use super::words::KnowledgeHostWords as W;

fn reread(app: &mut LiveApp) {
    let doc = &app.knowledge.doc;
    let Some(document) = doc.id.clone() else {
        return;
    };
    let lang = doc.asked.clone();
    send(app, KnowledgeCall::Read { document, lang });
}

// Why: the variant as edited, ready to save over `expected`.
fn written(app: &mut LiveApp) -> Option<(KnowledgeDocumentId, String, KnowledgeSave)> {
    app.knowledge.doc.drain();
    let k = &app.knowledge;
    let read = k.doc.read.as_ref()?;
    let mut values = k.doc.values.clone();
    if let Some(space) = k.space(read.document.space.as_str()) {
        apply_words(&space.space.properties, &k.doc.fields, &mut values);
    }
    let title = k.doc.title.text.trim();
    let variant = &read.variant;
    let save = KnowledgeSave {
        expected_revision: Some(k.doc.conflict_at.unwrap_or(variant.revision)),
        variant: KnowledgeVariantWrite {
            title: if title.is_empty() {
                variant.title.clone()
            } else {
                title.to_owned()
            },
            description: variant.description.clone(),
            body: k.doc.source.markdown(),
            front_matter: variant.front_matter.clone(),
            properties: values,
        },
    };
    Some((read.document.id.clone(), variant.lang.clone(), save))
}

pub(super) fn save(app: &mut LiveApp) {
    let Some((document, lang, save)) = written(app) else {
        return;
    };
    app.knowledge.doc.save = DocumentSave::Saving;
    send(
        app,
        KnowledgeCall::Save {
            document,
            lang,
            save: Box::new(save),
        },
    );
}

// Why: a property changed while editing waits for Save; changed while
// reading it is saved at once, as `DynWork` does.
fn property_changed(app: &mut LiveApp) {
    app.knowledge.doc.choosing = None;
    if app.knowledge.doc.mode == KnowledgeMode::Edit {
        app.knowledge.doc.save = DocumentSave::Dirty;
    } else {
        save(app);
    }
}

fn leave_edit(app: &mut LiveApp, to: KnowledgeMode) {
    let doc = &mut app.knowledge.doc;
    doc.drain();
    if doc.source.is_dirty() || doc.save == DocumentSave::Dirty {
        doc.confirm_discard = true;
        return;
    }
    doc.mode = to;
    doc.editor.set_read_only(true);
}

fn discard(app: &mut LiveApp) {
    let locale = app.locale;
    let doc = &mut app.knowledge.doc;
    doc.mode = KnowledgeMode::Read;
    doc.reset(locale);
    super::document::words_fields(app);
}

fn pick(app: &mut LiveApp, intent: &I) {
    let (I::Choose(row) | I::ToggleTag(row)) = intent else {
        return;
    };
    let Some((name, value)) = split_pick(row) else {
        return;
    };
    let values = &mut app.knowledge.doc.values;
    if matches!(intent, I::Choose(_)) {
        choose(values, name, value);
    } else {
        toggle_tag(values, name, value);
    }
    property_changed(app);
}

pub fn document_intent(app: &mut LiveApp, intent: I) {
    let doc = &mut app.knowledge.doc;
    match intent {
        I::OpenCrumb(row) => open(app, &row.0, None),
        I::ToggleProperties => doc.properties_open = !doc.properties_open,
        I::ToggleFlag(row) => {
            toggle_flag(&mut doc.values, &row.0);
            property_changed(app);
        },
        I::OpenChoice(row) => doc.choosing = Some(row.0),
        I::CloseChoice => doc.choosing = None,
        pick_ @ (I::Choose(_) | I::ToggleTag(_)) => pick(app, &pick_),
        I::OpenFile(row) => super::files::open_file(app, &row.0),
        I::Save | I::KeepMine => save(app),
        I::Discard => leave_edit(app, KnowledgeMode::Read),
        I::ConfirmDiscard => {
            discard(app);
            super::guard::discarded(app);
        },
        I::KeepEditing => super::guard::kept(app),
        I::TakeTheirs => {
            doc.save = DocumentSave::Clean;
            doc.conflict_at = None;
            reread(app);
        },
        I::Retry => reread(app),
    }
}

pub fn modes_intent(app: &mut LiveApp, intent: KnowledgeModesIntent) {
    let offline = app.knowledge.offline();
    let doc = &mut app.knowledge.doc;
    match intent {
        KnowledgeModesIntent::Edit if doc.blocked(offline).is_none() => {
            doc.mode = KnowledgeMode::Edit;
            doc.editor.set_read_only(false);
        },
        KnowledgeModesIntent::Edit => {},
        KnowledgeModesIntent::Read if doc.mode == KnowledgeMode::Edit => {
            leave_edit(app, KnowledgeMode::Read);
        },
        KnowledgeModesIntent::Source if doc.mode == KnowledgeMode::Edit => {
            leave_edit(app, KnowledgeMode::Source);
        },
        KnowledgeModesIntent::Read => doc.mode = KnowledgeMode::Read,
        KnowledgeModesIntent::Source => doc.mode = KnowledgeMode::Source,
    }
}

fn create_from(app: &mut LiveApp, from: &str) {
    let doc = &app.knowledge.doc;
    let (Some(read), Some(asked)) = (&doc.read, doc.asked.clone()) else {
        return;
    };
    if read.variant.lang != from {
        return;
    }
    let v = &read.variant;
    let save = KnowledgeSave {
        expected_revision: None,
        variant: KnowledgeVariantWrite {
            title: v.title.clone(),
            description: v.description.clone(),
            body: v.body.clone(),
            front_matter: v.front_matter.clone(),
            properties: v.properties.clone(),
        },
    };
    let document = read.document.id.clone();
    app.knowledge.doc.creating_lang = true;
    send(
        app,
        KnowledgeCall::Save {
            document,
            lang: asked,
            save: Box::new(save),
        },
    );
}

pub fn language_intent(app: &mut LiveApp, intent: KnowledgeLanguageIntent) {
    match intent {
        KnowledgeLanguageIntent::OpenMenu => app.knowledge.doc.languages_open = true,
        KnowledgeLanguageIntent::CloseMenu => app.knowledge.doc.languages_open = false,
        KnowledgeLanguageIntent::Choose(lang) => {
            app.knowledge.doc.languages_open = false;
            if let Some(id) = app.knowledge.doc.id.clone() {
                open(app, id.as_str(), Some(lang.0));
            }
        },
        KnowledgeLanguageIntent::CreateFrom(from) => create_from(app, &from.0),
    }
}

pub(super) fn on_saved(
    app: &mut LiveApp,
    document: &KnowledgeDocumentId,
    result: Result<Box<KnowledgeVariant>, KnowledgeProblem>,
) {
    let locale = app.locale;
    let doc = &mut app.knowledge.doc;
    if doc.id.as_ref() != Some(document) {
        return;
    }
    if doc.creating_lang {
        doc.creating_lang = false;
        match result {
            Ok(variant) => open(app, document.as_str(), Some(variant.lang)),
            Err(problem) => toast(app, W::NotChanged, problem),
        }
        return;
    }
    match result {
        Ok(variant) => {
            doc.source.mark_saved();
            doc.save = DocumentSave::Saved;
            doc.conflict_at = None;
            if let Some(read) = doc.read.as_mut() {
                for summary in read.variants.iter_mut().filter(|s| s.lang == variant.lang) {
                    summary.revision = variant.revision;
                    summary.title.clone_from(&variant.title);
                }
                read.variant = *variant;
            }
            read_tree(app);
        },
        Err(KnowledgeProblem::Offline) => doc.save = DocumentSave::Offline,
        Err(problem) => {
            doc.save = DocumentSave::Failed {
                cause: problem.words().text(locale).to_owned(),
            };
        },
    }
}

pub(super) fn on_conflict(
    app: &mut LiveApp,
    document: &KnowledgeDocumentId,
    current: i32,
    theirs: Option<&KnowledgeRevision>,
) {
    let doc = &mut app.knowledge.doc;
    if doc.id.as_ref() != Some(document) {
        return;
    }
    doc.conflict_at = Some(current);
    doc.save = DocumentSave::Conflict {
        theirs: DocumentRevision {
            number: current,
            by: theirs
                .and_then(|r| r.author.as_ref())
                .map(|u| u.as_str().to_owned()),
            ago: theirs.map_or_else(|| ago(chrono::Utc::now()), |r| ago(r.created_at)),
        },
    };
}
