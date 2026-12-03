//! The last tree read drawn as the views' document tree: the spaces and
//! their documents in order, the tree changes not yet confirmed laid over
//! them, and each row's children drawn once the row has first opened.

use systemprompt_models::knowledge::KnowledgeLevel;
use systemprompt_models::knowledge::exchange::{KnowledgeTreeEntry, KnowledgeTreeSpace};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::knowledge::tree::{
    DocChildren, DocKind, DocTree, DocTreeNode, DocTreeSpace,
};
use systemprompt_ui_views::knowledge::{KnowledgeRead, KnowledgeRight, SpaceOrigin};
use systemprompt_ui_views::transcript::RowRef;

use super::{KnowledgeProblem, KnowledgeState, TreePending};

/// One document as the tree places it, with the changes not yet confirmed.
#[derive(Debug, Clone)]
struct Placed {
    id: String,
    parent: Option<String>,
    position: i32,
    // Why: the index a move not yet confirmed puts it at among its siblings.
    moved: Option<usize>,
    title: String,
    level: KnowledgeLevel,
}

#[must_use]
pub(super) const fn right(level: Option<KnowledgeLevel>) -> KnowledgeRight {
    match level {
        Some(KnowledgeLevel::Manage) => KnowledgeRight::Manage,
        Some(KnowledgeLevel::Write) => KnowledgeRight::Write,
        Some(KnowledgeLevel::Read | KnowledgeLevel::NoAccess) | None => KnowledgeRight::Read,
    }
}

#[must_use]
pub(super) fn read_state(state: &KnowledgeState, locale: Locale) -> KnowledgeRead {
    match (state.problem, state.wire.is_some()) {
        (None, true) => KnowledgeRead::Ready,
        (None, false) => KnowledgeRead::Loading,
        (Some(KnowledgeProblem::Offline), _) => KnowledgeRead::Offline { saved: None },
        (Some(KnowledgeProblem::Denied), _) => KnowledgeRead::Denied { rule: None },
        (Some(problem), _) => KnowledgeRead::Failed {
            cause: problem.words().text(locale).to_owned(),
        },
    }
}

fn placed(state: &KnowledgeState, entry: &KnowledgeTreeEntry) -> Option<Placed> {
    let id = entry.document.id.as_str().to_owned();
    let mut out = Placed {
        parent: entry
            .document
            .parent
            .as_ref()
            .map(|p| p.as_str().to_owned()),
        position: entry.document.position,
        moved: None,
        title: entry.title.clone(),
        level: entry.level,
        id,
    };
    for change in state.changes.iter().filter(|c| c.document == out.id) {
        match &change.pending {
            TreePending::Title(title) => out.title.clone_from(title),
            TreePending::Moved { parent, index } => {
                out.parent.clone_from(parent);
                out.moved = Some(*index);
            },
            TreePending::Trashed => return None,
            TreePending::Restored => {},
        }
    }
    Some(out)
}

fn children<'a>(all: &'a [Placed], parent: Option<&str>) -> Vec<&'a Placed> {
    let mut kept: Vec<&Placed> = all
        .iter()
        .filter(|p| p.parent.as_deref() == parent && p.moved.is_none())
        .collect();
    kept.sort_by_key(|p| p.position);
    for moved in all.iter().filter(|p| p.parent.as_deref() == parent) {
        if let Some(index) = moved.moved {
            kept.insert(index.min(kept.len()), moved);
        }
    }
    kept
}

fn nodes(state: &KnowledgeState, all: &[Placed], parent: Option<&str>) -> Vec<DocTreeNode> {
    children(all, parent)
        .into_iter()
        .map(|p| {
            let row = RowRef(p.id.clone());
            let has = all
                .iter()
                .any(|c| c.parent.as_deref() == Some(p.id.as_str()));
            let children = if !has {
                DocChildren::Ready(Vec::new())
            } else if state.opened.contains(&row) {
                DocChildren::Ready(nodes(state, all, Some(&p.id)))
            } else {
                DocChildren::Unread
            };
            DocTreeNode {
                id: row,
                title: p.title.clone(),
                kind: DocKind::Document,
                right: right(Some(p.level)),
                children,
            }
        })
        .collect()
}

fn space(state: &KnowledgeState, s: &KnowledgeTreeSpace) -> DocTreeSpace {
    let all: Vec<Placed> = s
        .documents
        .iter()
        .filter(|e| e.document.trashed_at.is_none())
        .filter_map(|e| placed(state, e))
        .collect();
    DocTreeSpace {
        id: RowRef(s.space.id.as_str().to_owned()),
        name: s.space.name.clone(),
        origin: SpaceOrigin::Native,
        right: right(s.level),
        documents: DocChildren::Ready(nodes(state, &all, None)),
    }
}

#[must_use]
pub fn doc_tree(state: &KnowledgeState, locale: Locale) -> DocTree {
    let mut tree = DocTree::new(read_state(state, locale));
    tree.locale = locale;
    if let Some(wire) = &state.wire {
        tree.spaces = wire.spaces.iter().map(|s| space(state, s)).collect();
    }
    tree.expanded.clone_from(&state.expanded);
    tree.current = state
        .doc
        .id
        .as_ref()
        .map(|id| RowRef(id.as_str().to_owned()));
    tree.focus.clone_from(&state.focus);
    tree.renaming.clone_from(&state.renaming);
    tree.trash.clone_from(&state.trash);
    tree
}
