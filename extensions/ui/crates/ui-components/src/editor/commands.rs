//! Editing commands as values.
//!
//! What a toolbar, a slash menu or a binding asks of the editor, so every
//! such caller goes through one door and the field is rebuilt after each.

use super::model::{BlockKey, BlockKind, EditMark};
use super::state::BlockEditor;

/// An editing command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditCommand {
    Undo,
    Redo,
    SelectAll,
    ToggleMark(EditMark),
    SetLink(Option<String>),
    ClearMarks,
    SetKind(BlockKind),
    InsertAtom(BlockKind),
    InsertTable { rows: usize, cols: usize },
    InsertRow { below: bool },
    DeleteRow,
    InsertColumn { after: bool },
    DeleteColumn,
    Indent,
    Outdent,
    ToggleTodo(BlockKey),
}

impl BlockEditor {
    // Why: answers whether the command changed anything; a read-only
    // editor takes only Select All.
    pub fn command(&mut self, command: &EditCommand) -> bool {
        self.pull();
        if self.read_only && *command != EditCommand::SelectAll {
            return false;
        }
        let d = &mut self.doc;
        let done = match command {
            EditCommand::Undo => d.undo(),
            EditCommand::Redo => d.redo(),
            EditCommand::SelectAll => {
                d.select_all();
                true
            },
            EditCommand::ToggleMark(mark) => d.toggle_mark(mark),
            EditCommand::SetLink(href) => d.set_link(href.as_deref()),
            EditCommand::ClearMarks => d.clear_marks(),
            EditCommand::SetKind(kind) => d.set_kind(kind),
            EditCommand::InsertAtom(kind) => d.insert_atom(kind.clone()),
            EditCommand::InsertTable { rows, cols } => {
                d.insert_table(*rows, *cols);
                true
            },
            EditCommand::InsertRow { below } => d.insert_row(*below),
            EditCommand::DeleteRow => d.delete_row(),
            EditCommand::InsertColumn { after } => d.insert_column(*after),
            EditCommand::DeleteColumn => d.delete_column(),
            EditCommand::Indent => d.indent(1),
            EditCommand::Outdent => d.indent(-1),
            EditCommand::ToggleTodo(key) => d.index_of(*key).is_some_and(|i| d.toggle_todo(i)),
        };
        self.load();
        done
    }
}
