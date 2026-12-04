//! A knowledge document's page, as `DynWork`'s Brain draws it.
//!
//! The breadcrumbs from the space down, the title, the mode switch and the
//! language switch, the revision and who wrote it, the fallback notice,
//! the typed properties (beside the body at Wide, above it otherwise), the
//! body as read, as Markdown source or in the block editor, the save bar
//! with its conflict and discard choices, and the document's files. A
//! press never changes the document here; it hands the host an intent.

mod bindings;
mod body;
mod files;
mod head;
pub mod markdown;
mod model;
mod properties;
mod source;
mod words;

pub use bindings::knowledge_document_bindings;
pub use model::{
    DocumentCrumb, DocumentFile, DocumentRevision, DocumentSave, KnowledgeDocumentPage,
    KnowledgeLoad, KnowledgeProperty, PropertyChoice, PropertyField, WordsKind, property_pick,
    split_pick,
};
pub use source::MarkdownSource;

use std::collections::BTreeMap;

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::editor::{BlockEditor, EditorLens};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::language::LanguageSend;
use super::modes::ModesSend;
use crate::governance::touch_height;
use crate::transcript::RowRef;
use words::DocumentWords as W;

pub const KNOWLEDGE_DOCUMENT_KEY: &str = "knowledge-document";
pub const KNOWLEDGE_CRUMBS_KEY: &str = "knowledge-crumbs";
pub const KNOWLEDGE_TITLE_KEY: &str = "knowledge-title";
pub const KNOWLEDGE_REVISION_KEY: &str = "knowledge-revision";
pub const KNOWLEDGE_STATE_KEY: &str = "knowledge-document-state";
pub use body::{
    KNOWLEDGE_BODY_KEY, KNOWLEDGE_CONFLICT_KEY, KNOWLEDGE_DISCARD_KEY, KNOWLEDGE_EDITOR_KEY,
    KNOWLEDGE_SAVE_KEY, KNOWLEDGE_SOURCE_KEY,
};
pub use files::KNOWLEDGE_FILES_KEY;
pub use properties::KNOWLEDGE_PROPERTIES_KEY;

/// What a press or a key on the document page asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeDocumentIntent {
    OpenCrumb(RowRef),
    ToggleProperties,
    // Why: the property name of a yes or no property.
    ToggleFlag(RowRef),
    OpenChoice(RowRef),
    CloseChoice,
    // Why: "property/value", as `property_pick` writes it.
    Choose(RowRef),
    ToggleTag(RowRef),
    OpenFile(RowRef),
    Save,
    // Why: Cancel while editing; the host asks first when there are edits.
    Discard,
    ConfirmDiscard,
    KeepEditing,
    KeepMine,
    TakeTheirs,
    Retry,
}

/// How the page hands an intent to the host's state.
pub type DocumentSend<S> = fn(&mut S, KnowledgeDocumentIntent);

/// How a field's edit is reached in the host's state, by property name.
pub type FieldLens<S> = for<'a> fn(&'a mut S, &str) -> &'a mut TextEdit;

/// The host's lenses onto its state and its intent handlers.
#[derive(Debug)]
pub struct KnowledgeDocumentHost<S> {
    pub send: DocumentSend<S>,
    pub modes: ModesSend<S>,
    pub language: LanguageSend<S>,
    pub title: fn(&mut S) -> &mut TextEdit,
    pub field: FieldLens<S>,
    pub editor: EditorLens<S>,
}

impl<S> Clone for KnowledgeDocumentHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for KnowledgeDocumentHost<S> {}

/// What the host holds for the edit this frame: the block editor over the
/// body, the title field and one field per words property.
#[derive(Debug, Clone, Copy)]
pub struct KnowledgeDocumentParts<'a> {
    pub editor: &'a BlockEditor,
    pub title: &'a TextEdit,
    pub fields: &'a BTreeMap<String, TextEdit>,
    pub size: SizeClass,
}

pub(crate) type Cx = (SizeClass, systemprompt_ui_components::locale::Locale);

fn ready<S: 'static>(
    t: &'static Tokens,
    page: &KnowledgeDocumentPage,
    (parts, host): (KnowledgeDocumentParts<'_>, KnowledgeDocumentHost<S>),
    layer: &mut Vec<El>,
) -> El {
    let cx = (parts.size, page.locale);
    let body = body::body(t, page, (parts, host), layer);
    let props = properties::panel(t, page, (parts, host), layer);
    let main = if parts.size == SizeClass::Wide {
        row()
            .w_full()
            .gap(t.layout.space.lg)
            .child(body.grow(2.0).shrink().min_w(t.layout.space.none))
            .child(props.grow(1.0).shrink().min_w(t.layout.space.none))
    } else {
        let shown = page.properties_open || !parts.size.is_compact();
        col()
            .w_full()
            .gap(t.layout.space.md)
            .children(shown.then_some(props))
            .child(body)
    };
    col()
        .w_full()
        .gap(t.layout.space.md)
        .child(head::head(t, page, host, cx, layer))
        .child(main)
        .children(files::files(t, page, cx, host.send))
}

fn blocked<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    cx: Cx,
    send: DocumentSend<S>,
) -> Option<El> {
    let (size, l) = cx;
    let el = match &page.load {
        KnowledgeLoad::Nothing => Empty::new(
            KNOWLEDGE_STATE_KEY,
            W::NoDocumentTitle.text(l),
            W::NoDocument.text(l),
        )
        .glyph(&kit_glyphs::FILE_TEXT)
        .build(t, size),
        KnowledgeLoad::Loading => Skeleton::new(KNOWLEDGE_STATE_KEY, W::Loading.text(l))
            .lines(6)
            .build(t),
        KnowledgeLoad::Refused { reason } => Callout::new(
            KNOWLEDGE_STATE_KEY,
            CalloutTone::Warning,
            W::Refused.text(l),
            reason.clone(),
        )
        .size_class(size)
        .build(t),
        KnowledgeLoad::Failed { cause } => {
            let note = Callout::new(
                KNOWLEDGE_STATE_KEY,
                CalloutTone::Danger,
                W::Failed.text(l),
                cause.clone(),
            )
            .size_class(size)
            .build(t);
            let retry = ButtonProps::new("knowledge-retry", W::Retry.text(l))
                .kind(ButtonKind::Secondary)
                .view(t, move |s: &mut S| send(s, KnowledgeDocumentIntent::Retry))
                .min_h(touch_height(t, size));
            col()
                .w_full()
                .gap(t.layout.space.sm)
                .child(note)
                .child(retry)
        },
        KnowledgeLoad::Ready | KnowledgeLoad::Offline => return None,
    };
    Some(el)
}

pub fn knowledge_document<S: 'static>(
    t: &'static Tokens,
    page: &KnowledgeDocumentPage,
    parts: KnowledgeDocumentParts<'_>,
    host: KnowledgeDocumentHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let (size, l) = (parts.size, page.locale);
    let s = &t.layout.space;
    body::discard_dialog(t, page, host.send, layer);
    let offline = (page.load == KnowledgeLoad::Offline).then(|| {
        InlineNotice::new("knowledge-offline", W::Offline.text(l))
            .size_class(size)
            .build(t)
    });
    let content = blocked(t, page, (size, l), host.send)
        .unwrap_or_else(|| ready(t, page, (parts, host), layer));
    col()
        .key(KNOWLEDGE_DOCUMENT_KEY)
        .role("region")
        .label(if page.title.is_empty() {
            W::Page.text(l).to_owned()
        } else {
            page.title.clone()
        })
        .w_full()
        // Why: the column's own inset mirrors the tree's trailing inset off
        // the hairline, so an empty state here starts at the same gutter as
        // the tree's; stacked at Compact the page gutter is the only one.
        .px(if size.is_compact() { s.none } else { s.md })
        .py(s.md)
        .gap(s.md)
        .children(offline)
        .child(content)
}
