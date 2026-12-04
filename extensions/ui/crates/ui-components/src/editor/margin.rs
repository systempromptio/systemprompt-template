//! The editor's entry points and its right margin: beside every block, when
//! the caller asks for one, a column its marks sit in (a comment mark),
//! drawn inside the block's own row so a mark follows its block as the text
//! above it grows.

use std::rc::Rc;

use super::model::BlockKey;
use super::peers::PeerMark;
use super::state::BlockEditor;
use super::view::{EditorLens, rows};
use crate::margin_mark::{MarginMark, margin as column};
use crate::theme::rune::El;
use crate::theme::{Embedded, Tokens, UiTheme};

pub(crate) type Margin<S> = Option<Rc<[(BlockKey, MarginMark<S>)]>>;

pub(crate) type MarginRef<'a, S> = Option<&'a [(BlockKey, MarginMark<S>)]>;

type MarkVersion = Option<(usize, Option<(String, String, usize, bool)>)>;

fn mark_at<S>(margin: MarginRef<'_, S>, key: BlockKey) -> Option<&MarginMark<S>> {
    margin?
        .iter()
        .find(|(at, _)| *at == key)
        .map(|(_, mark)| mark)
}

// Why: with a margin a block's drawing depends on its place (the margin is
// named by it) and on its mark.
pub(crate) fn mark_version<S: 'static>(
    margin: MarginRef<'_, S>,
    (i, key): (usize, BlockKey),
) -> MarkVersion {
    margin?;
    let mark = mark_at(margin, key).map(|m| {
        let (key, label, count, current) = m.version();
        (key.to_owned(), label.to_owned(), count, current)
    });
    Some((i, mark))
}

pub(crate) fn beside<S: 'static>(
    t: &Tokens,
    margin: MarginRef<'_, S>,
    (i, key): (usize, BlockKey),
    block: El,
) -> El {
    if margin.is_none() {
        return block.w_full();
    }
    crate::theme::rune::row()
        .w_full()
        .gap(t.layout.space.sm)
        .child(block.grow(1.0).shrink().min_w(t.layout.space.none))
        .child(column(t, i, mark_at(margin, key)))
}

// Why: kept for the hosts that have not yet passed their frame's tokens;
// it draws with the Systemprompt brand's light set whatever the window
// shows, so a caller moves to `editor_view_with`.
#[must_use]
pub fn editor_view<S: 'static>(s: &BlockEditor, lens: EditorLens<S>) -> El {
    editor_view_with(
        UiTheme::embedded(Embedded::Systemprompt).tokens(false),
        s,
        lens,
    )
}

#[must_use]
pub fn editor_view_with<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    lens: EditorLens<S>,
) -> El {
    editor_view_peers(t, s, lens, Vec::new())
}

#[must_use]
pub fn editor_view_peers<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    lens: EditorLens<S>,
    peers: Vec<PeerMark>,
) -> El {
    rows(t, s, lens, peers.into(), None)
}

// Why: the editor with its right margin: every block has the margin column
// (`margin_key` by its place), and the blocks `marks` names carry theirs.
#[must_use]
pub fn editor_view_margin<S: 'static>(
    t: &'static Tokens,
    s: &BlockEditor,
    (lens, peers): (EditorLens<S>, Vec<PeerMark>),
    marks: Vec<(BlockKey, MarginMark<S>)>,
) -> El {
    rows(t, s, lens, peers.into(), Some(marks.into()))
}
