//! The open document as this window holds it, and drawn as the views'
//! document page: its variant, properties, files, modes and languages, the
//! Markdown source the editor writes into, and where its save stands.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use systemprompt_identifiers::KnowledgeDocumentId;
use systemprompt_models::knowledge::exchange::{KnowledgeAssetView, KnowledgeDocumentRead};
use systemprompt_models::knowledge::{KnowledgeLevel, PropertyValues};
use systemprompt_ui_views::components::editor::BlockEditor;
use systemprompt_ui_views::components::locale::{Catalogue, Elapsed, Locale};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::knowledge::document::{DocumentSave, KnowledgeLoad, MarkdownSource};
use systemprompt_ui_views::knowledge::modes::{EditBlocked, KnowledgeMode};

use super::super::LiveApp;
use super::effect::{DocumentRead, KnowledgeCall, KnowledgeProblem};
use super::properties::fields_for;
use super::tree_intents::send;

const EDITOR_KEY: &str = "knowledge-body-editor";

/// The open document, its edit and its save.
#[derive(Debug)]
pub struct DocDesk {
    pub id: Option<KnowledgeDocumentId>,
    // Why: the language asked for, which the variant shown may not be.
    pub asked: Option<String>,
    pub read: Option<KnowledgeDocumentRead>,
    pub assets: Vec<KnowledgeAssetView>,
    pub load: KnowledgeLoad,
    pub mode: KnowledgeMode,
    pub source: MarkdownSource,
    pub editor: BlockEditor,
    pub title: TextEdit,
    pub fields: BTreeMap<String, TextEdit>,
    pub values: PropertyValues,
    pub save: DocumentSave,
    // Why: the revision a refused save found, which Keep mine saves over.
    pub conflict_at: Option<i32>,
    pub confirm_discard: bool,
    pub properties_open: bool,
    pub choosing: Option<String>,
    pub languages_open: bool,
    pub creating_lang: bool,
}

impl Default for DocDesk {
    fn default() -> Self {
        let source = MarkdownSource::new("");
        let mut editor = BlockEditor::open(EDITOR_KEY, &source, Locale::En);
        editor.set_read_only(true);
        Self {
            id: None,
            asked: None,
            read: None,
            assets: Vec::new(),
            load: KnowledgeLoad::Nothing,
            mode: KnowledgeMode::Read,
            source,
            editor,
            title: TextEdit::default(),
            fields: BTreeMap::new(),
            values: PropertyValues::new(),
            save: DocumentSave::Clean,
            conflict_at: None,
            confirm_discard: false,
            properties_open: true,
            choosing: None,
            languages_open: false,
            creating_lang: false,
        }
    }
}

#[must_use]
pub(super) fn ago(at: DateTime<Utc>) -> Elapsed {
    let seconds = (Utc::now() - at).num_seconds();
    Elapsed::from_seconds(u64::try_from(seconds).unwrap_or(0))
}

impl DocDesk {
    // Why: the edit and the source start again from what was read.
    pub fn reset(&mut self, locale: Locale) {
        let Some(read) = &self.read else {
            return;
        };
        let variant = &read.variant;
        self.source = MarkdownSource::new(&variant.body);
        self.editor = BlockEditor::open(EDITOR_KEY, &self.source, locale);
        self.editor.set_read_only(self.mode != KnowledgeMode::Edit);
        self.title = TextEdit::new(variant.title.clone());
        self.values.clone_from(&variant.properties);
        self.save = DocumentSave::Clean;
        self.conflict_at = None;
        self.confirm_discard = false;
        self.choosing = None;
    }

    // Why: the editor's edits since the last look, applied to the source.
    pub fn drain(&mut self) {
        let ops = self.editor.take_ops();
        if ops.is_empty() {
            return;
        }
        self.source.apply(&ops);
        if self.mode == KnowledgeMode::Edit
            && self.source.is_dirty()
            && matches!(self.save, DocumentSave::Clean | DocumentSave::Saved)
        {
            self.save = DocumentSave::Dirty;
        }
    }

    #[must_use]
    pub fn level(&self) -> KnowledgeLevel {
        self.read.as_ref().map_or(KnowledgeLevel::Read, |r| r.level)
    }

    #[must_use]
    pub fn blocked(&self, offline: bool) -> Option<EditBlocked> {
        let read = self.read.as_ref()?;
        if read.document.trashed_at.is_some() {
            Some(EditBlocked::Trashed)
        } else if self.level() < KnowledgeLevel::Write {
            Some(EditBlocked::NoRights)
        } else if offline || self.load == KnowledgeLoad::Offline {
            Some(EditBlocked::Offline)
        } else {
            None
        }
    }
}

pub(super) fn open(app: &mut LiveApp, id: &str, lang: Option<String>) {
    let Ok(document) = KnowledgeDocumentId::try_new(id.to_owned()) else {
        return;
    };
    let doc = &mut app.knowledge.doc;
    if doc.id.as_ref() != Some(&document) {
        *doc = DocDesk::default();
        doc.load = KnowledgeLoad::Loading;
    }
    doc.id = Some(document.clone());
    doc.asked.clone_from(&lang);
    send(app, KnowledgeCall::Read { document, lang });
}

pub(super) fn on_read(
    app: &mut LiveApp,
    document: &KnowledgeDocumentId,
    result: Result<Box<DocumentRead>, KnowledgeProblem>,
) {
    let locale = app.locale;
    let doc = &mut app.knowledge.doc;
    if doc.id.as_ref() != Some(document) {
        return;
    }
    let fresh = result.is_ok();
    match result {
        Ok(read) => {
            let DocumentRead { read, assets } = *read;
            doc.read = Some(read);
            doc.assets = assets;
            doc.load = KnowledgeLoad::Ready;
            doc.creating_lang = false;
            if doc.blocked(false).is_some() {
                doc.mode = KnowledgeMode::Read;
            }
            doc.reset(locale);
        },
        Err(KnowledgeProblem::Offline) if doc.read.is_some() => doc.load = KnowledgeLoad::Offline,
        Err(KnowledgeProblem::Denied | KnowledgeProblem::NotFound) => {
            doc.load = KnowledgeLoad::Refused {
                reason: KnowledgeProblem::Denied.words().text(locale).to_owned(),
            };
        },
        Err(problem) => {
            doc.load = KnowledgeLoad::Failed {
                cause: problem.words().text(locale).to_owned(),
            };
        },
    }
    if fresh {
        words_fields(app);
    }
}

pub(super) fn words_fields(app: &mut LiveApp) {
    let doc = &app.knowledge.doc;
    let Some(read) = &doc.read else {
        return;
    };
    let Some(space) = app.knowledge.space(read.document.space.as_str()) else {
        return;
    };
    let fields = fields_for(&space.space.properties, &doc.values);
    app.knowledge.doc.fields = fields;
}
