//! The open document drawn as the views' document page: its crumbs, its
//! variant and revision, properties, files, modes and languages.

use systemprompt_models::knowledge::KnowledgeLevel;
use systemprompt_models::knowledge::exchange::KnowledgeDocumentRead;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::knowledge::document::{
    DocumentCrumb, DocumentRevision, DocumentSave, KnowledgeDocumentPage,
};
use systemprompt_ui_views::knowledge::language::{
    KnowledgeLanguages, LanguageFallback, LanguageVariant,
};
use systemprompt_ui_views::knowledge::modes::KnowledgeModes;
use systemprompt_ui_views::transcript::RowRef;

use super::KnowledgeState;
use super::document::ago;
use super::properties::properties;

fn trail(state: &KnowledgeState, read: &KnowledgeDocumentRead) -> Vec<DocumentCrumb> {
    let mut out = Vec::new();
    let mut at = read.document.parent.as_ref();
    while let Some(parent) = at {
        let Some((_, entry)) = state.entry(parent.as_str()) else {
            break;
        };
        out.push(DocumentCrumb {
            id: RowRef(parent.as_str().to_owned()),
            title: entry.title.clone(),
        });
        at = entry.document.parent.as_ref();
    }
    out.reverse();
    out
}

fn languages(
    state: &KnowledgeState,
    read: &KnowledgeDocumentRead,
    locale: Locale,
) -> KnowledgeLanguages {
    let doc = &state.doc;
    let shown = read.variant.lang.clone();
    let langs = state
        .space(read.document.space.as_str())
        .map_or_else(|| vec![shown.clone()], |s| s.space.langs.clone());
    let variants = langs
        .into_iter()
        .map(|lang| LanguageVariant {
            revision: read
                .variants
                .iter()
                .find(|v| v.lang == lang)
                .map(|v| v.revision),
            lang,
        })
        .collect();
    let fallback = doc
        .asked
        .as_ref()
        .filter(|asked| **asked != shown)
        .map(|asked| LanguageFallback {
            asked: asked.clone(),
            shown: shown.clone(),
        });
    KnowledgeLanguages {
        locale,
        current: shown,
        variants,
        fallback,
        open: doc.languages_open,
        can_create: doc.level() >= KnowledgeLevel::Write && !state.offline(),
        creating: doc.creating_lang,
    }
}

#[must_use]
pub fn document_page(state: &KnowledgeState, locale: Locale) -> KnowledgeDocumentPage {
    let doc = &state.doc;
    let mut page = KnowledgeDocumentPage::new(locale);
    page.load = doc.load.clone();
    page.modes = KnowledgeModes {
        locale,
        mode: doc.mode,
        blocked: doc.blocked(state.offline()),
    };
    page.save = if state.offline() && doc.save == DocumentSave::Dirty {
        DocumentSave::Offline
    } else {
        doc.save.clone()
    };
    page.properties_open = doc.properties_open;
    page.choosing.clone_from(&doc.choosing);
    page.confirm_discard = doc.confirm_discard;
    let Some(read) = &doc.read else {
        return page;
    };
    let space = state.space(read.document.space.as_str());
    page.space = space.map(|s| s.space.name.clone()).unwrap_or_default();
    page.trail = trail(state, read);
    page.title.clone_from(&read.variant.title);
    page.body = doc.source.markdown();
    page.revision = Some(DocumentRevision {
        number: read.variant.revision,
        by: read
            .variant
            .updated_by
            .as_ref()
            .map(|u| u.as_str().to_owned()),
        ago: ago(read.variant.updated_at),
    });
    if let Some(space) = space {
        page.properties = properties(&space.space.properties, &doc.values, &doc.fields);
    }
    page.files = super::files::files(doc);
    page.languages = languages(state, read, locale);
    page
}
