//! The rename row: the kit's row editor in the line's place, with Save and
//! Cancel beside it.

use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::row_editor::{EditorRow, EditorRowKind, RowEditor, RowEvents};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};

use super::model::DocTree;
use super::rows::{act, row_key};
use super::walk::TreeLine;
use super::{DocTreeHost, DocTreeIntent};
use crate::knowledge::strings::{KnowledgeWords as W, one};

const fn keep<S>(_: &mut S) {}

// Why: the rename is one row; its remove button keeps it, and Cancel beside
// it hands the host the intent.
const fn drop_row<S>(_: &mut S, _: usize) {}

pub(super) fn rename_row<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    line: &TreeLine,
    (edit, size): (
        &systemprompt_ui_components::theme::rune::TextEdit,
        SizeClass,
    ),
    host: DocTreeHost<S>,
) -> El {
    let l = tree.locale;
    let key = row_key(line.id.as_str());
    let events = RowEvents {
        name: host.rename,
        value: None,
        add: keep::<S>,
        remove: drop_row::<S>,
    };
    let editor = RowEditor::new(
        format!("{key}-rename-field"),
        one(W::RenameField, l, ("name", &line.title)),
        EditorRowKind::List,
        events,
    )
    .rows(vec![EditorRow {
        name: edit,
        value: None,
        repeated: false,
    }])
    .max(1)
    .locale(l)
    .size_class(size)
    .build(t);
    let s = &t.layout.space;
    row()
        .key(key)
        .role("treeitem")
        .label(line.title.clone())
        .level(line.depth + 1)
        .w_full()
        .pl(s.md.mul_add(
            f32::from(u16::try_from(line.depth).unwrap_or(u16::MAX)),
            s.xs,
        ))
        .gap(s.xs)
        .center_y()
        .child(editor.grow(1.0))
        .child(act(
            t,
            ("doc-tree-rename-save".to_owned(), W::Save.text(l)),
            size,
            (host.send, DocTreeIntent::SaveRename),
        ))
        .child(act(
            t,
            ("doc-tree-rename-cancel".to_owned(), W::Cancel.text(l)),
            size,
            (host.send, DocTreeIntent::CancelRename),
        ))
}
