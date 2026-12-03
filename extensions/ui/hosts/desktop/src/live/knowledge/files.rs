//! The open document's files: drawn as the page's file list, opened by a
//! download kept on disk, and added from the file dialog or a drop.

use std::path::PathBuf;

use systemprompt_identifiers::KnowledgeDocumentId;
use systemprompt_models::knowledge::exchange::KnowledgeAssetView;
use systemprompt_ui_views::knowledge::document::DocumentFile;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp};
use super::document::DocDesk;
use super::effect::{KnowledgeCall, KnowledgeEffect, KnowledgeProblem};
use super::events::toast;
use super::tree_intents::send;
use super::words::KnowledgeHostWords as W;

pub(super) fn files(doc: &DocDesk) -> Vec<DocumentFile> {
    doc.assets
        .iter()
        .map(|a| DocumentFile {
            id: RowRef(a.id.as_str().to_owned()),
            name: a.name.clone(),
            size_bytes: u64::try_from(a.size_bytes).unwrap_or(0),
            inline: a.inline,
        })
        .collect()
}

pub(super) fn open_file(app: &mut LiveApp, id: &str) {
    let Some(asset) = app
        .knowledge
        .doc
        .assets
        .iter()
        .find(|a| a.id.as_str() == id)
    else {
        return;
    };
    let (asset, name) = (asset.id.clone(), asset.name.clone());
    send(app, KnowledgeCall::Download { asset, name });
}

pub fn choose_files(app: &mut LiveApp) {
    if app.knowledge.doc.id.is_some() {
        app.push(Effect::Knowledge(KnowledgeEffect::ChooseFiles));
    }
}

pub fn add_files(app: &mut LiveApp, paths: Vec<PathBuf>) {
    let Some(document) = app.knowledge.doc.id.clone() else {
        return;
    };
    for path in paths {
        send(
            app,
            KnowledgeCall::Upload {
                document: document.clone(),
                path,
            },
        );
    }
}

pub(super) fn on_uploaded(
    app: &mut LiveApp,
    document: &KnowledgeDocumentId,
    result: Result<Box<KnowledgeAssetView>, KnowledgeProblem>,
) {
    match result {
        Ok(asset) if app.knowledge.doc.id.as_ref() == Some(document) => {
            let assets = &mut app.knowledge.doc.assets;
            assets.retain(|a| a.id != asset.id);
            assets.push(*asset);
        },
        Ok(_) => {},
        Err(problem) => toast(app, W::NotUploaded, problem),
    }
}

pub(super) fn on_downloaded(
    app: &mut LiveApp,
    name: String,
    result: Result<Vec<u8>, KnowledgeProblem>,
) {
    match result {
        Ok(bytes) => app.push(Effect::Knowledge(KnowledgeEffect::Keep { name, bytes })),
        Err(problem) => toast(app, W::NotDownloaded, problem),
    }
}
