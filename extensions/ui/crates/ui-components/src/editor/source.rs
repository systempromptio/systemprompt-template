//! Where an editor's blocks come from.
//!
//! The caller's document (the shared collaborative copy a view holds), read
//! whole when the editor opens or its structure changes, and block by block
//! when collaborators edit text.

use super::model::{BlockKey, EditBlock};
use super::state::BlockEditor;

/// A document the editor reads. The editor never writes it: its edits come
/// out as operations (`BlockEditor::take_ops`) the source applies itself.
pub trait DocumentSource {
    fn read_blocks(&self) -> Vec<EditBlock>;
    fn read_block(&self, key: BlockKey) -> Option<EditBlock>;
}

/// What changed in the source since the editor last read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceChange {
    Structure,
    Blocks(Vec<BlockKey>),
}

impl BlockEditor {
    // Why: a collaborator's edit landed in the source: the editor's copy
    // takes it, the carets stay on their blocks by key, and the caret's
    // field is rebuilt when its own block changed.
    pub fn refresh(&mut self, source: &impl DocumentSource, change: &SourceChange) {
        self.pull();
        let doc = &mut self.doc;
        let anchor = doc.key_pos(doc.anchor);
        let caret = doc.key_pos(doc.caret);
        let mut reload = false;
        match change {
            SourceChange::Structure => {
                doc.blocks = source.read_blocks();
                doc.shape += 1;
                reload = true;
            },
            SourceChange::Blocks(keys) => {
                for key in keys {
                    let Some(i) = doc.index_of(*key) else {
                        continue;
                    };
                    reload |= *key == caret.key;
                    if let Some(b) = source.read_block(*key) {
                        doc.blocks[i] = b;
                    } else {
                        // Why: the blocks below slide up, so the field's
                        // loaded index names another block now.
                        doc.blocks.remove(i);
                        doc.shape += 1;
                        reload = true;
                    }
                }
            },
        }
        doc.ensure_one();
        doc.anchor = doc.resolve(anchor);
        doc.caret = doc.resolve(caret);
        if reload {
            self.load();
        }
    }
}
