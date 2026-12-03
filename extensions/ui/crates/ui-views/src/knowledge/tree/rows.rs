//! One line of the tree: the disclosure, the kind glyph and the title, the
//! space's origin, and on the row the keyboard is on or the open one the
//! actions the reader's access allows. The rename row puts the kit's row
//! editor in the line's place.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::Chip;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{Current, El, Icon, icon, row};
use systemprompt_ui_components::theme::rune_kit::glyphs;
use systemprompt_ui_components::{glyphs as kit, typography};

use super::model::DocTree;
use super::walk::{LineKind, TreeLine};
use super::{DocTreeIntent, TreeSend};
use crate::governance::touch_height;
use crate::knowledge::model::SpaceOrigin;
use crate::knowledge::strings::{KnowledgeWords as W, one};

#[must_use]
pub fn row_key(id: &str) -> String {
    format!("doc-tree-row-{id}")
}

const fn glyph(kind: LineKind, open: bool) -> &'static Icon {
    match kind {
        LineKind::Space => &kit::GRID,
        LineKind::Folder if open => &glyphs::FOLDER_OPEN,
        LineKind::Folder => &glyphs::FOLDER,
        LineKind::Document => &glyphs::FILE_TEXT,
    }
}

fn describe(tree: &DocTree, line: &TreeLine, origin: Option<SpaceOrigin>) -> String {
    let l = tree.locale;
    let mut parts: Vec<&str> = vec![match line.kind {
        LineKind::Space => W::Spaces.text(l),
        LineKind::Folder => W::Folder.text(l),
        LineKind::Document => W::Document.text(l),
    }];
    if let Some(origin) = origin {
        parts.push(origin.word(l));
    }
    if tree.current.as_ref() == Some(&line.id) {
        parts.push(W::OpenNow.text(l));
    }
    if !line.writable {
        parts.push(W::ReadOnly.text(l));
    }
    parts.join(", ")
}

fn disclosure<S: 'static>(
    t: &Tokens,
    line: &TreeLine,
    (l, size): (Locale, SizeClass),
    send: TreeSend<S>,
) -> El {
    let (word, mark, intent) = if line.open {
        (
            W::Collapse,
            &glyphs::CHEVRON_DOWN,
            DocTreeIntent::Collapse(line.id.clone()),
        )
    } else {
        (
            W::Expand,
            &glyphs::CARET_RIGHT,
            DocTreeIntent::Expand(line.id.clone()),
        )
    };
    IconButtonProps::new(
        format!("{}-toggle", row_key(line.id.as_str())),
        mark,
        one(word, l, ("name", &line.title)),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |s: &mut S| send(s, intent.clone()))
    .min_w(touch_height(t, size))
    .min_h(touch_height(t, size))
}

pub(super) fn act<S: 'static>(
    t: &Tokens,
    (key, label): (String, &str),
    size: SizeClass,
    (send, intent): (TreeSend<S>, DocTreeIntent),
) -> El {
    ButtonProps::new(key, label.to_owned())
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, intent.clone()))
        .min_h(touch_height(t, size))
}

fn new_in<S: 'static>(
    t: &Tokens,
    line: &TreeLine,
    (l, size): (Locale, SizeClass),
    send: TreeSend<S>,
) -> [El; 2] {
    let base = row_key(line.id.as_str());
    let (doc, folder) = (
        DocTreeIntent::NewDocument(line.id.clone()),
        DocTreeIntent::NewFolder(line.id.clone()),
    );
    [
        IconButtonProps::new(
            format!("{base}-new-document"),
            &glyphs::PLUS,
            W::NewDocument.text(l),
        )
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, doc.clone()))
        .min_w(touch_height(t, size))
        .min_h(touch_height(t, size)),
        IconButtonProps::new(
            format!("{base}-new-folder"),
            &kit::FOLDER_PLUS,
            W::NewFolder.text(l),
        )
        .kind(IconButtonKind::Ghost)
        .view(t, move |s: &mut S| send(s, folder.clone()))
        .min_w(touch_height(t, size))
        .min_h(touch_height(t, size)),
    ]
}

fn actions<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    line: &TreeLine,
    size: SizeClass,
    send: TreeSend<S>,
) -> Vec<El> {
    let l = tree.locale;
    let here = tree.focus.as_ref() == Some(&line.id) || tree.current.as_ref() == Some(&line.id);
    if !here || !line.writable {
        return Vec::new();
    }
    let base = row_key(line.id.as_str());
    let mut out = Vec::new();
    if line.kind != LineKind::Document {
        out.extend(new_in(t, line, (l, size), send));
    }
    if line.kind != LineKind::Space {
        out.push(act(
            t,
            (format!("{base}-rename"), W::Rename.text(l)),
            size,
            (send, DocTreeIntent::Rename(line.id.clone())),
        ));
        out.push(act(
            t,
            (format!("{base}-trash"), W::Trash.text(l)),
            size,
            (send, DocTreeIntent::Trash(line.id.clone())),
        ));
    }
    out
}

pub(super) fn line_row<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    line: &TreeLine,
    (size, origin): (SizeClass, Option<SpaceOrigin>),
    send: TreeSend<S>,
) -> El {
    let s = &t.layout.space;
    let l = tree.locale;
    let current = tree.current.as_ref() == Some(&line.id);
    let focused = tree.focus.as_ref() == Some(&line.id);
    let press = match line.kind {
        LineKind::Document => DocTreeIntent::Open(line.id.clone()),
        _ if line.open => DocTreeIntent::Collapse(line.id.clone()),
        _ => DocTreeIntent::Expand(line.id.clone()),
    };
    let mut root = row()
        .key(row_key(line.id.as_str()))
        .role("treeitem")
        .label(line.title.clone())
        .description(describe(tree, line, origin))
        .level(line.depth + 1)
        .focusable(true)
        .focus_selected(focused)
        .w_full()
        .min_h(touch_height(t, size))
        .pl(s.md.mul_add(
            f32::from(u16::try_from(line.depth).unwrap_or(u16::MAX)),
            s.xs,
        ))
        .pr(s.xs)
        .gap(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .on_press(move |st: &mut S| send(st, press.clone()));
    if line.expandable {
        root = root
            .expanded(line.open)
            .child(disclosure(t, line, (l, size), send));
    }
    if current {
        root = root
            .current(Current::Page)
            .fill(t.colors.interaction_selected);
    }
    root = root
        .child(
            icon(glyph(line.kind, line.open), t.icons.md)
                .color(t.kit.c.icon_muted)
                .a11y_hidden(),
        )
        .child(
            typography::body(t, size, line.title.clone())
                .grow(1.0)
                .shrink()
                .min_w(s.none)
                .truncate()
                .a11y_hidden(),
        );
    if let Some(origin) = origin.filter(|o| *o != SpaceOrigin::Native) {
        root = root.child(
            Chip::new(
                format!("{}-origin", row_key(line.id.as_str())),
                origin.word(l),
            )
            .size_class(size)
            .build(t)
            .a11y_hidden(),
        );
    }
    root.children(actions(t, tree, line, size, send))
}
