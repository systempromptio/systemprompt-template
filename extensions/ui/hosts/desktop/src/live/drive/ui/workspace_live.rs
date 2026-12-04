//! The open document as the live editor holds it, once its session has a
//! replica: the outline from its headings as they are typed, the heading
//! the caret is in, the part each block is drawn as and the field a press
//! focuses, so the rail and the marks follow the live text.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::components::editor::{BlockEditor, BlockKind};
use systemprompt_ui_views::drive::workspace::{DocBody, DocHeading};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;

// Why: the editor is the body once the document's session holds a replica.
#[must_use]
pub(crate) fn joined(app: &LiveApp, id: &DocumentId) -> bool {
    app.drive
        .ui
        .edit
        .live
        .as_ref()
        .is_some_and(|l| &l.id == id && l.source.is_some())
}

fn editor<'a>(app: &'a LiveApp, id: &DocumentId) -> Option<&'a BlockEditor> {
    joined(app, id).then_some(&app.drive.ui.edit.editor)
}

// Why: the live editor's headings, each named by its block's place, with
// the one the caret is in or under.
#[must_use]
pub(super) fn outline(app: &LiveApp, id: &DocumentId) -> Option<(Vec<DocHeading>, Option<usize>)> {
    let editor = editor(app, id)?;
    let doc = editor.doc();
    let headings: Vec<DocHeading> = doc
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let BlockKind::Heading { level } = b.kind else {
                return None;
            };
            let text = b.plain();
            let text = text.trim();
            (!text.is_empty()).then(|| DocHeading {
                id: RowRef(i.to_string()),
                paragraph: i,
                level,
                text: text.to_owned(),
            })
        })
        .collect();
    let caret = doc.caret().block;
    let current = headings.iter().rposition(|h| h.paragraph <= caret);
    Some((headings, current))
}

// Why: each block's part while editing, each paragraph's while reading.
#[must_use]
pub(super) fn blocks(app: &LiveApp, id: &DocumentId, body: &DocBody) -> Vec<String> {
    if let Some(editor) = editor(app, id) {
        return (0..editor.doc().blocks().len())
            .filter_map(|i| editor.block_part(i))
            .collect();
    }
    match body {
        DocBody::Markdown(paras) | DocBody::Text(paras) => {
            (0..paras.len()).map(|i| format!("para-{i}")).collect()
        },
        _ => Vec::new(),
    }
}

#[must_use]
pub(super) fn focus(app: &LiveApp, id: &DocumentId) -> Option<String> {
    editor(app, id)
        .filter(|e| !e.is_read_only())
        .map(BlockEditor::field_part)
}

// Why: a heading pressed in the rail puts the caret at its block's start
// while editing.
pub(super) fn go_to(app: &mut LiveApp, id: &DocumentId, block: usize) {
    if joined(app, id) {
        app.drive.ui.edit.editor.go_to(block);
    }
}
