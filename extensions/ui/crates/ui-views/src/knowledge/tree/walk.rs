//! The tree as the lines it draws, in order, and what the keyboard and a
//! drag do over them: the next row to focus, and where a dropped document
//! lands. The host calls these to turn an intent into its new state.

use super::DocTreeIntent;
use super::model::{DocKind, DocTree, DocTreeNode};
use crate::transcript::RowRef;

/// What a line of the tree is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    Space,
    Folder,
    Document,
}

/// One drawn line of the tree, with where it sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeLine {
    pub id: RowRef,
    pub title: String,
    pub kind: LineKind,
    pub depth: u32,
    pub space: usize,
    pub parent: Option<RowRef>,
    pub sibling: usize,
    pub expandable: bool,
    pub open: bool,
    pub writable: bool,
}

/// Where a dropped document goes: its space, its new parent (none for the
/// space's top) and its place among that parent's children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocMove {
    pub document: RowRef,
    pub space: RowRef,
    pub parent: Option<RowRef>,
    pub index: usize,
}

#[must_use]
pub fn tree_lines(tree: &DocTree) -> Vec<TreeLine> {
    let mut out = Vec::new();
    for (index, space) in tree.spaces.iter().enumerate() {
        let open = tree.is_open(&space.id);
        out.push(TreeLine {
            id: space.id.clone(),
            title: space.name.clone(),
            kind: LineKind::Space,
            depth: 0,
            space: index,
            parent: None,
            sibling: index,
            expandable: true,
            open,
            writable: space.allows_moves(),
        });
        if open {
            let writable = space.allows_moves();
            walk(
                tree,
                space.documents.nodes(),
                (index, None, 1, writable),
                &mut out,
            );
        }
    }
    out
}

fn walk(
    tree: &DocTree,
    nodes: &[DocTreeNode],
    (space, parent, depth, writable): (usize, Option<&RowRef>, u32, bool),
    out: &mut Vec<TreeLine>,
) {
    for (sibling, node) in nodes.iter().enumerate() {
        let open = node.expandable() && tree.is_open(&node.id);
        out.push(TreeLine {
            id: node.id.clone(),
            title: node.title.clone(),
            kind: match node.kind {
                DocKind::Folder => LineKind::Folder,
                DocKind::Document => LineKind::Document,
            },
            depth,
            space,
            parent: parent.cloned(),
            sibling,
            expandable: node.expandable(),
            open,
            writable: writable && node.right.can_write(),
        });
        if open {
            let next = (space, Some(&node.id), depth + 1, writable);
            walk(tree, node.children.nodes(), next, out);
        }
    }
}

// Why: the space whose documents a drag moves: the one holding the row the
// keyboard is on, else the open document's, so one list's indices name
// one space's rows.
// Why: read over the lines a caller already flattened, so a draw walks
// the tree once.
#[must_use]
pub fn active_space(tree: &DocTree, lines: &[TreeLine]) -> Option<usize> {
    let find = |id: &RowRef| lines.iter().find(|l| &l.id == id).map(|l| l.space);
    tree.focus
        .as_ref()
        .and_then(find)
        .or_else(|| tree.current.as_ref().and_then(find))
}

#[must_use]
pub fn space_lines(tree: &DocTree, space: usize) -> Vec<TreeLine> {
    tree_lines(tree)
        .into_iter()
        .filter(|l| l.space == space && l.kind != LineKind::Space)
        .collect()
}

// Why: the row the keyboard moves to: the line after, before, first or
// last; a collapse on a closed row climbs to its parent and an expand on
// an open one steps into its first child, as a tree view does.
#[must_use]
pub fn focus_after(tree: &DocTree, intent: &DocTreeIntent) -> Option<RowRef> {
    let lines = tree_lines(tree);
    let at = tree
        .focus
        .as_ref()
        .and_then(|f| lines.iter().position(|l| &l.id == f));
    let pick = |i: usize| lines.get(i).map(|l| l.id.clone());
    match intent {
        DocTreeIntent::FocusFirst => pick(0),
        DocTreeIntent::FocusLast => lines.len().checked_sub(1).and_then(pick),
        DocTreeIntent::FocusNext => at.map_or(Some(0), |i| Some(i + 1)).and_then(pick),
        DocTreeIntent::FocusPrevious => at.map_or(Some(0), |i| i.checked_sub(1)).and_then(pick),
        DocTreeIntent::Collapse(id) => {
            let line = lines.iter().find(|l| &l.id == id)?;
            if line.open {
                return None;
            }
            line.parent.clone().or_else(|| {
                (line.kind != LineKind::Space).then(|| tree.spaces[line.space].id.clone())
            })
        },
        DocTreeIntent::Expand(id) => {
            let i = lines.iter().position(|l| &l.id == id)?;
            let line = &lines[i];
            let child = lines.get(i + 1)?;
            (line.open && child.depth > line.depth).then(|| child.id.clone())
        },
        _ => None,
    }
}

// Why: a drop in the active space's list, from one index to another: going
// down it lands after the row it reaches (inside it when that row is
// open), going up before it. A row never lands inside itself, and only a
// space that allows moves takes a drop.
#[must_use]
pub fn dropped(tree: &DocTree, from: usize, to: usize) -> Option<DocMove> {
    let index = active_space(tree, &tree_lines(tree))?;
    let space = tree.spaces.get(index).filter(|s| s.allows_moves())?;
    let lines = space_lines(tree, index);
    let moved = lines.get(from).filter(|l| l.writable)?;
    let target = lines.get(to)?;
    if from == to || inside(&lines, from, to) {
        return None;
    }
    let (parent, at) = if to > from {
        if target.open {
            (Some(target.id.clone()), 0)
        } else {
            (target.parent.clone(), target.sibling + 1)
        }
    } else {
        (target.parent.clone(), target.sibling)
    };
    let same = parent == moved.parent && at > moved.sibling;
    Some(DocMove {
        document: moved.id.clone(),
        space: space.id.clone(),
        parent,
        // Why: the index counts the siblings once the moved row has left.
        index: if same { at - 1 } else { at },
    })
}

fn inside(lines: &[TreeLine], from: usize, to: usize) -> bool {
    let depth = lines[from].depth;
    lines
        .iter()
        .skip(from + 1)
        .take_while(|l| l.depth > depth)
        .count()
        .checked_add(from)
        .is_some_and(|last| to > from && to <= last)
}
