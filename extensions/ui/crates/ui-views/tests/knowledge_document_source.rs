// The Markdown source under the kit's block editor: the editor's edit
// stream applied to the source leaves both with the same Markdown, dirty
// until the edit is undone or saved.

use systemprompt_ui_views::components::editor::{
    BlockEditor, BlockKind, DocumentSource, EditCommand, EditMark,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::knowledge::document::MarkdownSource;
use systemprompt_ui_views::knowledge::document::markdown::write_markdown;

use crate::knowledge_document_support::BODY;

fn open() -> (MarkdownSource, BlockEditor) {
    let source = MarkdownSource::new(BODY);
    let editor = BlockEditor::open("knowledge-test-editor", &source, Locale::En);
    (source, editor)
}

fn step(source: &mut MarkdownSource, editor: &mut BlockEditor, command: &EditCommand) {
    assert!(editor.command(command), "{command:?}");
    source.apply(&editor.take_ops());
    assert_eq!(source.markdown(), write_markdown(editor.doc().blocks()));
}

#[test]
fn a_loaded_body_is_clean_and_reads_as_written() {
    let (source, editor) = open();
    assert!(!source.is_dirty());
    assert_eq!(source.markdown(), BODY);
    assert_eq!(source.read_blocks().len(), editor.doc().blocks().len());
}

#[test]
fn marks_kinds_and_tables_reach_the_source() {
    let (mut source, mut editor) = open();
    step(&mut source, &mut editor, &EditCommand::SelectAll);
    step(
        &mut source,
        &mut editor,
        &EditCommand::ToggleMark(EditMark::Bold),
    );
    assert!(source.is_dirty());
    step(
        &mut source,
        &mut editor,
        &EditCommand::SetKind(BlockKind::Quote),
    );
    step(
        &mut source,
        &mut editor,
        &EditCommand::InsertTable { rows: 2, cols: 2 },
    );
    step(
        &mut source,
        &mut editor,
        &EditCommand::InsertColumn { after: true },
    );
}

#[test]
fn undo_back_to_the_start_is_clean_and_save_resets_dirty() {
    let (mut source, mut editor) = open();
    step(&mut source, &mut editor, &EditCommand::SelectAll);
    step(
        &mut source,
        &mut editor,
        &EditCommand::ToggleMark(EditMark::Italic),
    );
    step(&mut source, &mut editor, &EditCommand::Undo);
    assert!(!source.is_dirty());
    step(
        &mut source,
        &mut editor,
        &EditCommand::InsertAtom(BlockKind::Divider),
    );
    assert!(source.is_dirty());
    source.mark_saved();
    assert!(!source.is_dirty());
}
