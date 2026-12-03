//! The editor kit's document source backed by core's live Loro replica.
//!
//! Reads the replica's blocks as the kit's `EditBlock`s (a table as one row
//! block per row sharing the table's key), applies the kit's `EditOp`s as
//! replica writes, and turns an imported update into the `SourceChange` the
//! editor refreshes from. Keys are local to one adapter: each node id gets
//! one, and a block the editor minted keeps its minted key.

mod convert;
mod cursor;
mod ops;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;

use systemprompt_drive::collab::rich::LiveBlock;
use systemprompt_drive::collab::{LiveModelError, LiveReplica};
use systemprompt_identifiers::DocumentNodeId;
use systemprompt_ui_components::editor::{BlockKey, DocumentSource, EditBlock, SourceChange};

/// Why the adapter could not apply an edit or an update.
#[derive(Debug)]
pub enum LiveSourceError {
    Model(LiveModelError),
    Unknown(BlockKey),
}

impl fmt::Display for LiveSourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Model(_) => f.write_str("the live model refused the edit"),
            Self::Unknown(key) => write!(f, "no node for block key {}", key.0),
        }
    }
}

impl std::error::Error for LiveSourceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Model(e) => Some(e),
            Self::Unknown(_) => None,
        }
    }
}

impl From<LiveModelError> for LiveSourceError {
    fn from(e: LiveModelError) -> Self {
        Self::Model(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Block(DocumentNodeId),
    Row {
        table: DocumentNodeId,
        row: DocumentNodeId,
        cells: Vec<Option<DocumentNodeId>>,
    },
    Table(DocumentNodeId),
}

#[derive(Debug, Default)]
struct KeyBook {
    keys: HashMap<DocumentNodeId, BlockKey>,
    nodes: HashMap<BlockKey, Node>,
    next: u64,
}

impl KeyBook {
    fn key(&mut self, id: &DocumentNodeId) -> BlockKey {
        if let Some(key) = self.keys.get(id) {
            return *key;
        }
        self.next += 1;
        let key = BlockKey(self.next);
        self.keys.insert(id.clone(), key);
        key
    }

    fn bind(&mut self, key: BlockKey, id: &DocumentNodeId, node: Node) {
        self.keys.insert(id.clone(), key);
        self.nodes.insert(key, node);
    }

    // Why: a block deleted here leaves the book, so a long session's book
    // holds the blocks the document has, not every block it ever had.
    fn forget(&mut self, key: BlockKey) {
        let Some(Node::Block(id) | Node::Table(id) | Node::Row { row: id, .. }) =
            self.nodes.remove(&key)
        else {
            return;
        };
        if self.keys.get(&id) == Some(&key) {
            self.keys.remove(&id);
        }
    }
}

/// A live document the block editor reads and writes through.
#[derive(Debug)]
pub struct LiveSource {
    replica: LiveReplica,
    book: RefCell<KeyBook>,
}

impl LiveSource {
    #[must_use]
    pub fn new(replica: LiveReplica) -> Self {
        Self {
            replica,
            book: RefCell::new(KeyBook::default()),
        }
    }

    #[must_use]
    pub const fn replica(&self) -> &LiveReplica {
        &self.replica
    }

    pub fn take_update(&mut self) -> Result<Option<Vec<u8>>, LiveSourceError> {
        Ok(self.replica.take_update()?)
    }

    // Why: an update from the session lands here; the answer is what the
    // editor's `refresh` takes. A touched table rebuilds the structure,
    // since its rows are blocks of their own in the editor.
    pub fn receive(&mut self, update: &[u8]) -> Result<SourceChange, LiveSourceError> {
        let changes = self.replica.apply_update(update)?;
        if changes.structure {
            return Ok(SourceChange::Structure);
        }
        let book = self.book.borrow();
        let mut keys = Vec::new();
        for id in &changes.touched {
            let Some(key) = book.keys.get(id) else {
                continue;
            };
            if matches!(book.nodes.get(key), Some(Node::Table(_))) {
                return Ok(SourceChange::Structure);
            }
            keys.push(*key);
        }
        Ok(SourceChange::Blocks(keys))
    }

    fn blocks_of(&self, live: &LiveBlock) -> Vec<EditBlock> {
        let mut book = self.book.borrow_mut();
        let key = book.key(&live.id);
        let Some(table) = &live.table else {
            book.nodes.insert(key, Node::Block(live.id.clone()));
            return vec![convert::block(key, live)];
        };
        book.nodes.insert(key, Node::Table(live.id.clone()));
        let header = usize::try_from(table.header_rows).unwrap_or(usize::MAX);
        table
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let row_key = book.key(&row.id);
                let cells = row
                    .cells
                    .iter()
                    .map(|c| c.blocks.first().map(|b| b.id.clone()));
                book.nodes.insert(
                    row_key,
                    Node::Row {
                        table: live.id.clone(),
                        row: row.id.clone(),
                        cells: cells.collect(),
                    },
                );
                convert::row(row_key, key, i < header, row)
            })
            .collect()
    }
}

impl DocumentSource for LiveSource {
    fn read_blocks(&self) -> Vec<EditBlock> {
        self.replica
            .read_document()
            .blocks
            .iter()
            .flat_map(|b| self.blocks_of(b))
            .collect()
    }

    fn read_block(&self, key: BlockKey) -> Option<EditBlock> {
        let node = self.book.borrow().nodes.get(&key).cloned()?;
        match node {
            Node::Block(id) => self
                .replica
                .read_block(&id)
                .map(|b| convert::block(key, &b)),
            Node::Row { table, row, .. } => {
                let live = self.replica.read_block(&table)?;
                let blocks = self.blocks_of(&live);
                let book = self.book.borrow();
                let found = book.keys.get(&row).copied();
                drop(book);
                blocks.into_iter().find(|b| Some(b.key) == found)
            },
            Node::Table(_) => None,
        }
    }
}
