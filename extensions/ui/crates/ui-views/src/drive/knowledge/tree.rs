//! The knowledge folders as a tree: one row per node at its depth, the
//! folder glyph and name, and its languages read out with it. A press opens
//! the node's document.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, icon, row, text};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::typography::TextRole;

use super::model::KnowledgeNode;
use super::page::node_key;
use super::state::KnowledgePage;
use super::strings::{KnowledgeWords as W, languages};
use super::{KnowledgeDispatch, KnowledgeHost, KnowledgeIntent};
use crate::drive::row_height;

const fn indent(t: &Tokens) -> f32 {
    t.layout.space.md
}

pub(super) fn frame(t: &Tokens, key: String, depth: u32, size: SizeClass) -> El {
    let s = &t.layout.space;
    let depth = u16::try_from(depth).unwrap_or(u16::MAX);
    row()
        .key(key)
        .w_full()
        .min_h(row_height(t, size))
        .pl(indent(t).mul_add(f32::from(depth), s.xs))
        .pr(s.sm)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
}

fn label(node: &KnowledgeNode, locale: Locale) -> String {
    W::NodeLabel.say(
        locale,
        &[
            ("name", node.name.as_str()),
            ("languages", languages(locale, &node.languages()).as_str()),
        ],
    )
}

fn node_row<S: 'static>(
    t: &Tokens,
    node: &KnowledgeNode,
    selected: bool,
    (size, locale): (SizeClass, Locale),
    send: KnowledgeDispatch<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let mut root = frame(t, node_key(&node.id.0), node.depth, size)
        .role("treeitem")
        .label(label(node, locale))
        .level(node.depth + 1)
        .focus_selected(selected);
    if selected {
        root = root.fill(t.colors.interaction_selected);
    }
    let glyph = if selected {
        &glyphs::FOLDER_OPEN
    } else {
        &glyphs::FOLDER
    };
    root = root
        .child(icon(glyph, t.icons.md).color(k.c.icon_muted).a11y_hidden())
        .child(
            text(node.name.clone())
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    let target = node.id.clone();
    k.interactive(root.focusable(true))
        .focus_ring(
            systemprompt_ui_components::focus::width(t),
            s.none,
            systemprompt_ui_components::focus::color(t),
        )
        .on_press_tx(move |state: &mut S, _| {
            send(state, KnowledgeIntent::OpenNode(target.clone()));
        })
}

pub(super) fn tree<S: 'static>(
    t: &Tokens,
    page: &KnowledgePage,
    host: KnowledgeHost<S>,
    size: SizeClass,
) -> El {
    let locale = page.locale;
    let open = page.open.as_ref().map(|o| &o.node);
    col()
        .key("knowledge-tree")
        .role("tree")
        .label(W::Tree.text(locale))
        .w_full()
        .focus_group()
        .children(
            page.nodes
                .iter()
                .map(|node| node_row(t, node, open == Some(&node.id), (size, locale), host.send)),
        )
}
