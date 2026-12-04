//! The tree's furniture: the heading with the trash toggle, the trash
//! shelf with each document's restore, and the footer saying who reads.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::typography;

use super::model::DocTree;
use super::{DocTreeIntent, TreeSend};
use crate::governance::touch_height;
use crate::knowledge::strings::{KnowledgeWords as W, one};

pub(super) fn toolbar<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    size: SizeClass,
    send: TreeSend<S>,
) -> El {
    let l = tree.locale;
    let word = if tree.trash.open {
        W::HideTrash
    } else {
        W::ShowTrash
    };
    // Why: a bare ghost label read as stray text; the quiet secondary shape
    // says it is a control, open or closed, and expanded says which.
    let kind = ButtonKind::Secondary;
    row()
        .key("doc-tree-toolbar")
        .role("toolbar")
        .label(W::Tree.text(l))
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(
            typography::section_title(t, size, W::Spaces.text(l))
                .level(2)
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .truncate(),
        )
        .child(
            ButtonProps::new("doc-tree-trash-toggle", word.text(l))
                .kind(kind)
                .size(ButtonSize::Small)
                .view(t, move |s: &mut S| send(s, DocTreeIntent::ToggleTrash))
                .expanded(tree.trash.open)
                .min_h(touch_height(t, size)),
        )
}

pub(super) fn trash<S: 'static>(
    t: &Tokens,
    tree: &DocTree,
    size: SizeClass,
    send: TreeSend<S>,
) -> El {
    let l = tree.locale;
    let shelf = col()
        .key("doc-tree-trash")
        .role("list")
        .label(W::TrashTitle.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(
            typography::section_title(t, size, W::TrashTitle.text(l))
                .level(3)
                .a11y_hidden(),
        );
    if tree.trash.items.is_empty() {
        return shelf
            .child(EmptyState::new("doc-tree-trash-empty", W::TrashEmpty.text(l)).build(t));
    }
    shelf.children(tree.trash.items.iter().map(|item| {
        let id = item.id.clone();
        let from = one(W::TrashedFrom, l, ("space", &item.space));
        row()
            .key(format!("doc-tree-trashed-{}", item.id.as_str()))
            .role("listitem")
            .label(item.title.clone())
            .description(from.clone())
            .w_full()
            .gap(t.layout.space.xs)
            .center_y()
            .min_h(touch_height(t, size))
            .child(
                typography::body(t, size, item.title.clone())
                    .grow(1.0)
                    .shrink()
                    .min_w(t.layout.space.none)
                    .truncate()
                    .a11y_hidden(),
            )
            .child(typography::meta(t, size, from).a11y_hidden())
            .child(
                ButtonProps::new(
                    format!("doc-tree-restore-{}", item.id.as_str()),
                    W::Restore.text(l),
                )
                .kind(ButtonKind::Secondary)
                .size(ButtonSize::Small)
                .disabled(!item.can_restore)
                .view(t, move |s: &mut S| {
                    send(s, DocTreeIntent::Restore(id.clone()));
                })
                .min_h(touch_height(t, size)),
            )
    }))
}

pub(super) fn footer(t: &Tokens, l: Locale, user: &str, size: SizeClass) -> El {
    let text = one(W::FooterText, l, ("user", user));
    col()
        .key("doc-tree-footer")
        .role("note")
        .label(W::FooterTitle.text(l))
        .description(text.clone())
        .w_full()
        .gap(t.layout.space.xxs)
        .child(typography::body_strong(t, size, W::FooterTitle.text(l)).a11y_hidden())
        .child(typography::meta(t, size, text).wrap().a11y_hidden())
}
