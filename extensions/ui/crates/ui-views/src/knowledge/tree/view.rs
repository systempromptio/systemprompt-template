//! The tree drawn: the spaces heading and the trash toggle, each space with
//! its lines (on the kit's drag list in the active space where it allows
//! moves), the loading and failed lines of a folder read as it opens, the
//! trash shelf, and the footer saying who reads.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::drag_list::{DragItem, DragList};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::page::Empty;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, ScrollSpec, Tx, col, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::typography;

use super::model::{DocChildren, DocTree, DocTreeNode};
use super::rename::rename_row;
use super::rows::{line_row, row_key};
use super::walk::{LineKind, TreeLine, active_space, tree_lines};
use super::{DocTreeHost, DocTreeInput, DocTreeIntent, TreeSend, shelf, states};
use crate::governance::touch_height;
use crate::knowledge::strings::{KnowledgeWords as W, one};

pub const DOC_TREE_KEY: &str = "knowledge-tree";

type Frame<'a, S> = (&'a DocTreeInput<'a>, DocTreeHost<S>, SizeClass);

fn node<'a>(nodes: &'a [DocTreeNode], id: &crate::transcript::RowRef) -> Option<&'a DocTreeNode> {
    nodes.iter().find_map(|n| {
        if &n.id == id {
            Some(n)
        } else {
            node(n.children.nodes(), id)
        }
    })
}

fn children_of<'a>(tree: &'a DocTree, line: &TreeLine) -> Option<&'a DocChildren> {
    let space = tree.spaces.get(line.space)?;
    if line.kind == LineKind::Space {
        return Some(&space.documents);
    }
    node(space.documents.nodes(), &line.id).map(|n| &n.children)
}

// Why: under an open row whose children are not there yet, a line says
// they load, or that they failed with the retry, or that a space is empty.
fn under<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    line: &TreeLine,
    size: SizeClass,
    send: TreeSend<S>,
) -> Option<El> {
    if !line.open {
        return None;
    }
    let l = tree.locale;
    let key = format!("{}-children", row_key(line.id.as_str()));
    let pad = t.layout.space.md.mul_add(
        f32::from(u16::try_from(line.depth + 1).unwrap_or(u16::MAX)),
        t.layout.space.xs,
    );
    match children_of(tree, line)? {
        DocChildren::Loading | DocChildren::Unread => Some(
            typography::caption(t, size, W::ChildrenLoading.text(l))
                .key(key)
                .role("status")
                .busy(true)
                .pl(pad),
        ),
        DocChildren::Failed => {
            let id = line.id.clone();
            Some(
                row()
                    .key(key)
                    .role("alert")
                    .label(W::ChildrenFailed.text(l))
                    .gap(t.layout.space.xs)
                    .center_y()
                    .pl(pad)
                    .child(typography::caption(t, size, W::ChildrenFailed.text(l)).a11y_hidden())
                    .child(
                        ButtonProps::new(
                            format!("{}-retry", row_key(line.id.as_str())),
                            W::Retry.text(l),
                        )
                        .kind(ButtonKind::Ghost)
                        .size(ButtonSize::Small)
                        .view(t, move |s: &mut S| {
                            send(s, DocTreeIntent::RetryChildren(id.clone()));
                        })
                        .min_h(touch_height(t, size)),
                    ),
            )
        },
        DocChildren::Ready(list) if list.is_empty() && line.kind == LineKind::Space => {
            Some(EmptyState::new(key, W::SpaceEmpty.text(l)).build(t).pl(pad))
        },
        DocChildren::Ready(_) => None,
    }
}

fn line<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    line: &TreeLine,
    (input, host, size): Frame<'_, S>,
) -> El {
    let origin = (line.kind == LineKind::Space).then(|| tree.spaces[line.space].origin);
    let drawn = if tree.renaming.as_ref() == Some(&line.id) {
        rename_row(t, tree, line, (input.rename, size), host)
    } else {
        line_row(t, tree, line, (size, origin), host.send)
    };
    match under(t, tree, line, size, host.send) {
        Some(extra) => col().w_full().child(drawn).child(extra),
        None => drawn,
    }
}

fn space_block<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    (head, docs, active): (&TreeLine, &[TreeLine], Option<usize>),
    frame: Frame<'_, S>,
    layer: &mut Vec<El>,
) -> El {
    let (input, host, size) = frame;
    let block = col()
        .key(format!("{}-space", row_key(head.id.as_str())))
        .w_full()
        .child(line(t, tree, head, frame));
    // Why: the kit's move menu is below the touch size at Compact, so a
    // phone gets the plain rows until the kit's list fits a finger.
    let movable =
        !size.is_compact() && active == Some(head.space) && tree.spaces[head.space].allows_moves();
    if !movable || docs.is_empty() || tree.renaming.is_some() {
        return block.children(docs.iter().map(|d| line(t, tree, d, frame)));
    }
    let mut list = DragList::new(
        format!("{}-moves", row_key(head.id.as_str())),
        one(W::MoveList, tree.locale, ("space", &head.title)),
        host.drag,
        host.moved,
    )
    .locale(tree.locale)
    .size_class(size)
    .reduced_motion(input.reduced_motion);
    for d in docs {
        list = list.item(DragItem {
            id: d.id.as_str().to_owned(),
            label: d.title.clone(),
            body: line(t, tree, d, frame),
        });
    }
    block.child(list.build(t, input.drag, layer))
}

fn keys<S: 'static>(
    tree: &DocTree,
    lines: &[TreeLine],
    send: TreeSend<S>,
) -> impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static {
    let focused = tree
        .focus
        .as_ref()
        .and_then(|f| lines.iter().find(|l| &l.id == f))
        .cloned();
    let renaming = tree.renaming.is_some();
    move |s: &mut S, ev: &KeyEvent, _| {
        if ev.mods.alt {
            return false;
        }
        let on = |make: fn(crate::transcript::RowRef) -> DocTreeIntent| {
            focused.as_ref().map(|l| make(l.id.clone()))
        };
        let intent = match ev.key {
            Key::Escape if renaming => Some(DocTreeIntent::CancelRename),
            _ if renaming => None,
            Key::Down => Some(DocTreeIntent::FocusNext),
            Key::Up => Some(DocTreeIntent::FocusPrevious),
            Key::Home => Some(DocTreeIntent::FocusFirst),
            Key::End => Some(DocTreeIntent::FocusLast),
            Key::Right => on(DocTreeIntent::Expand),
            Key::Left => on(DocTreeIntent::Collapse),
            Key::Enter => match focused.as_ref() {
                Some(l) if l.kind == LineKind::Document => on(DocTreeIntent::Open),
                Some(l) if l.open => on(DocTreeIntent::Collapse),
                _ => on(DocTreeIntent::Expand),
            },
            _ => None,
        };
        intent.is_some_and(|i| {
            send(s, i);
            true
        })
    }
}

fn lines_view<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    frame: Frame<'_, S>,
    layer: &mut Vec<El>,
) -> El {
    let lines = tree_lines(tree);
    let active = active_space(tree, &lines);
    let mut body = col()
        .key("doc-tree-lines")
        .role("tree")
        .label(W::Tree.text(tree.locale))
        .w_full()
        .grow(1.0)
        .min_h(t.layout.space.none)
        .scroll(ScrollSpec::default())
        .focus_group()
        .on_key(keys(tree, &lines, frame.1.send));
    let mut i = 0;
    while let Some(head) = lines.get(i) {
        let count = lines[i + 1..]
            .iter()
            .take_while(|l| l.kind != LineKind::Space)
            .count();
        body = body.child(space_block(
            t,
            tree,
            (head, &lines[i + 1..=i + count], active),
            frame,
            layer,
        ));
        i += count + 1;
    }
    body
}

// Why: overlays (the drag list's move menus) mount in `layer`, the overlay
// the host places at its root.
pub fn knowledge_tree<S: 'static>(
    t: &Tokens,
    (tree, input): (&DocTree, &DocTreeInput<'_>),
    host: DocTreeHost<S>,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let l = tree.locale;
    let root = col()
        .key(DOC_TREE_KEY)
        .role("region")
        .label(W::Tree.text(l))
        .w_full()
        .h_full()
        .min_h(t.layout.space.none)
        .gap(t.layout.space.sm);
    let send = host.send;
    let retry = move |s: &mut S| send(s, DocTreeIntent::Retry);
    if let Some(state) = states::blocking(
        t,
        (&tree.read, !tree.spaces.is_empty()),
        (l, size),
        ("doc-tree", retry),
    ) {
        return root.child(state);
    }
    let mut root = root;
    if let Some(strip) = states::strip(t, &tree.read, (l, size), retry) {
        root = root.child(strip);
    }
    root = root.child(shelf::toolbar(t, tree, size, host.send));
    root = if tree.spaces.is_empty() {
        root.child(
            Empty::new(
                "doc-tree-empty",
                W::TreeEmpty.text(l),
                W::TreeEmptyLine.text(l),
            )
            .glyph(&kit_glyphs::FOLDER)
            .build(t, size),
        )
    } else {
        root.child(lines_view(t, tree, (input, host, size), layer))
    };
    if tree.trash.open {
        root = root.child(shelf::trash(t, tree, size, host.send));
    }
    match tree.user.as_deref() {
        Some(user) => root.child(shelf::footer(t, l, user, size)),
        None => root,
    }
}
