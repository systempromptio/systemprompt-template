//! The kit's edit operations written into the live replica.

use std::ops::Range;

use systemprompt_drive::collab::rich::LiveMarkKey;
use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::editor::{BlockKey, BlockKind, EditBlock, EditOp, Inline};

use super::convert::{chars, live_key, live_kind, live_mark, spans};
use super::{LiveSource, LiveSourceError, Node};

const INCLUSIVE: [LiveMarkKey; 4] = [
    LiveMarkKey::Bold,
    LiveMarkKey::Italic,
    LiveMarkKey::Underline,
    LiveMarkKey::Strike,
];

impl LiveSource {
    // Why: call with `BlockEditor::take_ops` after each input; an op naming a
    // block missing from the replica is skipped: a collaborator deleted it.
    pub fn apply(&mut self, ops: &[EditOp]) -> Result<(), LiveSourceError> {
        for op in ops {
            match self.apply_one(op) {
                Err(LiveSourceError::Unknown(_)) | Ok(()) => {},
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    fn node(&self, key: BlockKey) -> Result<Node, LiveSourceError> {
        self.book
            .borrow()
            .nodes
            .get(&key)
            .cloned()
            .ok_or(LiveSourceError::Unknown(key))
    }

    fn text_id(&self, key: BlockKey, cell: usize) -> Result<DocumentNodeId, LiveSourceError> {
        match self.node(key)? {
            Node::Block(id) => Ok(id),
            Node::Row { cells, .. } => cells
                .get(cell)
                .cloned()
                .flatten()
                .ok_or(LiveSourceError::Unknown(key)),
            Node::Table(_) => Err(LiveSourceError::Unknown(key)),
        }
    }

    fn top_id(&self, key: BlockKey) -> Result<DocumentNodeId, LiveSourceError> {
        Ok(match self.node(key)? {
            Node::Block(id) | Node::Table(id) | Node::Row { table: id, .. } => id,
        })
    }

    fn chars_of(&self, id: &DocumentNodeId, bytes: Range<usize>) -> Range<usize> {
        let text = self
            .replica
            .read_block(id)
            .map(|b| b.text())
            .unwrap_or_default();
        chars(&text, bytes.start)..chars(&text, bytes.end)
    }

    fn apply_one(&mut self, op: &EditOp) -> Result<(), LiveSourceError> {
        match op {
            EditOp::InsertText {
                block,
                cell,
                at,
                text,
            } => {
                let id = self.text_id(*block, *cell)?;
                let at = self.chars_of(&id, *at..*at).start;
                self.write_inline(&id, at, text)
            },
            EditOp::DeleteText {
                block, cell, range, ..
            } => {
                let id = self.text_id(*block, *cell)?;
                let range = self.chars_of(&id, range.clone());
                Ok(self.replica.delete_text(&id, range)?)
            },
            EditOp::AddMark {
                block,
                cell,
                range,
                mark,
            } => {
                let id = self.text_id(*block, *cell)?;
                let range = self.chars_of(&id, range.clone());
                match live_mark(mark) {
                    Some(mark) => Ok(self.replica.set_mark(&id, range, &mark)?),
                    None => Ok(()),
                }
            },
            EditOp::RemoveMark {
                block,
                cell,
                range,
                kind,
            } => {
                let id = self.text_id(*block, *cell)?;
                let range = self.chars_of(&id, range.clone());
                match live_key(*kind) {
                    Some(key) => Ok(self.replica.clear_mark(&id, range, key)?),
                    None => Ok(()),
                }
            },
            _ => self.apply_structure(op),
        }
    }

    fn apply_structure(&mut self, op: &EditOp) -> Result<(), LiveSourceError> {
        match op {
            EditOp::InsertBlock { after, block } => self.insert(*after, block),
            EditOp::DeleteBlock { block, .. } => {
                match self.node(block.key)? {
                    Node::Row { table, row, .. } => self.replica.delete_table_row(&table, &row)?,
                    Node::Block(id) | Node::Table(id) => self.replica.delete_block(&id)?,
                }
                self.book.borrow_mut().forget(block.key);
                Ok(())
            },
            EditOp::SplitBlock {
                block,
                at,
                new,
                kind,
            } => {
                let id = self.text_id(*block, 0)?;
                let at = self.chars_of(&id, *at..*at).start;
                let fresh = self.replica.split_block(&id, at)?;
                self.book
                    .borrow_mut()
                    .bind(*new, &fresh, Node::Block(fresh.clone()));
                self.set_kind(&fresh, kind)
            },
            EditOp::JoinBlocks { next, .. } => {
                let id = self.text_id(*next, 0)?;
                self.replica.join_with_previous(&id)?;
                Ok(())
            },
            EditOp::SetKind { block, kind } => {
                let id = self.text_id(*block, 0)?;
                self.set_kind(&id, kind)
            },
            EditOp::InsertColumn { table, at } => {
                let id = self.top_id(*table)?;
                Ok(self.replica.insert_table_column(&id, *at)?)
            },
            EditOp::DeleteColumn { table, at } => {
                let id = self.top_id(*table)?;
                Ok(self.replica.delete_table_column(&id, *at)?)
            },
            _ => Ok(()),
        }
    }

    fn set_kind(&mut self, id: &DocumentNodeId, kind: &BlockKind) -> Result<(), LiveSourceError> {
        match live_kind(kind) {
            Some(kind) => Ok(self.replica.set_block_kind(id, &kind)?),
            None => Ok(()),
        }
    }

    fn insert(
        &mut self,
        after: Option<BlockKey>,
        block: &EditBlock,
    ) -> Result<(), LiveSourceError> {
        if let BlockKind::Row { table, .. } = &block.kind {
            return self.insert_row(after, *table, block);
        }
        let Some(kind) = live_kind(&block.kind) else {
            return Ok(());
        };
        let after = after.map(|key| self.top_id(key)).transpose()?;
        let id = self.replica.insert_block(after.as_ref(), &kind)?;
        self.book
            .borrow_mut()
            .bind(block.key, &id, Node::Block(id.clone()));
        match block.cells.first() {
            Some(text) if kind.holds_text() => self.write_inline(&id, 0, text),
            _ => Ok(()),
        }
    }

    fn row_at(&self, table: &DocumentNodeId, after: Option<BlockKey>) -> usize {
        let rows = self
            .replica
            .read_block(table)
            .and_then(|b| b.table)
            .map(|t| t.rows)
            .unwrap_or_default();
        let after = after.and_then(|key| self.node(key).ok());
        match after {
            Some(Node::Row { table: t, row, .. }) if t == *table => rows
                .iter()
                .position(|r| r.id == row)
                .map_or(rows.len(), |i| i + 1),
            Some(Node::Table(t)) if t == *table => 0,
            _ => rows.len(),
        }
    }

    fn insert_row(
        &mut self,
        after: Option<BlockKey>,
        table: BlockKey,
        block: &EditBlock,
    ) -> Result<(), LiveSourceError> {
        let (table_id, row) = if let Ok(Node::Table(id)) = self.node(table) {
            let at = self.row_at(&id, after);
            let row = self.replica.insert_table_row(&id, at)?;
            (id, Some(row))
        } else {
            let after = after.map(|key| self.top_id(key)).transpose()?;
            let id = self
                .replica
                .insert_table(after.as_ref(), 1, block.cells.len())?;
            // Why: the kit's header flag lives on the table in the replica.
            if matches!(block.kind, BlockKind::Row { header: true, .. }) {
                self.replica.set_header_rows(&id, 1)?;
            }
            self.book
                .borrow_mut()
                .bind(table, &id, Node::Table(id.clone()));
            (id, None)
        };
        let Some(live) = self.replica.read_block(&table_id) else {
            return Ok(());
        };
        let first = live
            .table
            .as_ref()
            .and_then(|t| t.rows.first().map(|r| r.id.clone()));
        let Some(row) = row.or(first) else {
            return Ok(());
        };
        // Why: the new row takes the editor's key before the table is read,
        // so the read finds it there instead of minting a key of its own.
        self.book.borrow_mut().keys.insert(row.clone(), block.key);
        let read = self.blocks_of(&live);
        let book = self.book.borrow();
        let node = read
            .iter()
            .filter_map(|b| book.nodes.get(&b.key))
            .find(|n| matches!(n, Node::Row { row: r, .. } if *r == row))
            .cloned();
        drop(book);
        if let Some(node) = node {
            self.book.borrow_mut().bind(block.key, &row, node);
        }
        for (cell, text) in block.cells.iter().enumerate() {
            if let Ok(id) = self.text_id(block.key, cell) {
                self.write_inline(&id, 0, text)?;
            }
        }
        Ok(())
    }

    // Why: the replica's bold, italic, underline and strike grow over text
    // typed at their end; the kit says exactly which marks the new text has,
    // so the others are cleared over it.
    fn write_inline(
        &mut self,
        id: &DocumentNodeId,
        at: usize,
        text: &Inline,
    ) -> Result<(), LiveSourceError> {
        if text.text.is_empty() {
            return Ok(());
        }
        self.replica.insert_text(id, at, &text.text)?;
        let end = at + text.text.chars().count();
        for key in INCLUSIVE {
            if !spans(text).any(|s| live_key(s.mark.kind()) == Some(key)) {
                self.replica.clear_mark(id, at..end, key)?;
            }
        }
        for span in spans(text) {
            if let Some(mark) = live_mark(&span.mark) {
                let range = at + chars(&text.text, span.range.start)
                    ..at + chars(&text.text, span.range.end);
                self.replica.set_mark(id, range, &mark)?;
            }
        }
        Ok(())
    }
}
