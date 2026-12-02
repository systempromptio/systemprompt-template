//! Remote carets and selections in one block, resolved to byte offsets of
//! its text so the view can paint them in each person's colour.

use std::ops::Range;

use systemprompt_identifiers::DocumentNodeId;

use super::awareness::{CollabPeer, CollabPeerKey};

/// One remote caret in a block, with its selection when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollabMark {
    pub key: CollabPeerKey,
    pub name: String,
    pub agent: bool,
    pub caret: usize,
    pub selection: Option<Range<usize>>,
}

impl CollabMark {
    // Why: a person's colour is picked by their user id, the same as their
    // avatar; agents share one colour of their own.
    #[must_use]
    pub fn tint_id(&self) -> &str {
        if self.agent {
            "agent"
        } else {
            self.key.user.as_str()
        }
    }
}

// Why: `resolve` turns a cursor token into an offset in the block's text (the
// replica's `cursor_offset`); a token it cannot place drops that caret.
pub fn remote_marks(
    peers: &[&CollabPeer],
    block: &DocumentNodeId,
    len: usize,
    resolve: impl Fn(&str) -> Option<usize>,
) -> Vec<CollabMark> {
    peers
        .iter()
        .filter_map(|peer| {
            let cursor = peer.state.cursor.as_ref()?;
            if &cursor.block != block {
                return None;
            }
            let anchor = resolve(&cursor.anchor)?.min(len);
            let head = resolve(&cursor.head)?.min(len);
            let selection = (anchor != head).then(|| anchor.min(head)..anchor.max(head));
            Some(CollabMark {
                key: peer.key.clone(),
                name: peer.state.name.clone(),
                agent: peer.is_agent(),
                caret: head,
                selection,
            })
        })
        .collect()
}
