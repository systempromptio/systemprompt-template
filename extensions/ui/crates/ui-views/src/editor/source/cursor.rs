//! Carets between the editor and the replica: this reader's caret as a
//! Loro cursor token to announce, the replica swapped under the same keys
//! after a fresh join, the others' carets placed in a block's text, and a
//! table's header row switched.

use systemprompt_drive::collab::LiveReplica;
use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::editor::{BlockKey, EditBlock};

use super::convert::chars;
use super::{LiveSource, LiveSourceError, Node};
use crate::editor::collab::{CollabMark, CollabPeer, remote_marks};

fn bytes(text: &str, chars: usize) -> usize {
    text.char_indices()
        .nth(chars)
        .map_or(text.len(), |(at, _)| at)
}

impl LiveSource {
    // Why: a fresh join opens the replica again from its snapshot under a new
    // peer; the keys stay, so the editor's blocks and caret stay put.
    pub fn reopen(&mut self, replica: LiveReplica) {
        self.replica = replica;
    }

    fn text_node(&self, key: BlockKey, cell: usize) -> Option<DocumentNodeId> {
        match self.book.borrow().nodes.get(&key)? {
            Node::Block(id) => Some(id.clone()),
            Node::Row { cells, .. } => cells.get(cell).cloned().flatten(),
            Node::Table(_) => None,
        }
    }

    // Why: the table the row keyed `row` sits in shows its first row as a
    // header, or stops; answers whether the key named a table's row.
    pub fn toggle_header_row(&self, row: BlockKey) -> Result<bool, LiveSourceError> {
        let table = match self.book.borrow().nodes.get(&row) {
            Some(Node::Row { table, .. }) => table.clone(),
            _ => return Ok(false),
        };
        let shown = self
            .replica
            .read_block(&table)
            .and_then(|b| b.table)
            .is_some_and(|t| t.header_rows > 0);
        self.replica.set_header_rows(&table, u32::from(!shown))?;
        Ok(true)
    }

    #[must_use]
    pub fn node_of(&self, key: BlockKey) -> Option<DocumentNodeId> {
        self.text_node(key, 0)
    }

    // Why: the caret at a byte offset of a block's cell, as the node it sits
    // in and the replica's cursor token there.
    #[must_use]
    pub fn cursor(
        &self,
        key: BlockKey,
        cell: usize,
        at: usize,
    ) -> Option<(DocumentNodeId, String)> {
        let id = self.text_node(key, cell)?;
        let text = self.replica.read_block(&id)?.text();
        let token = self.replica.cursor_token(&id, chars(&text, at))?;
        Some((id, token))
    }

    // Why: the others' carets and selections in one block's first cell, in
    // byte offsets of its text, ready for the editor kit's peer marks.
    #[must_use]
    pub fn marks_in(&self, block: &EditBlock, peers: &[&CollabPeer]) -> Vec<CollabMark> {
        let Some(id) = self.text_node(block.key, 0) else {
            return Vec::new();
        };
        let text = block
            .cells
            .first()
            .map(|c| c.text.as_str())
            .unwrap_or_default();
        remote_marks(peers, &id, text.len(), |token| {
            self.replica.cursor_offset(token).map(|c| bytes(text, c))
        })
    }
}
