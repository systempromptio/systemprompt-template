//! The document's bar in the working pane: one compact row with the title,
//! the read or edit switch and an overflow menu for the rest (Info, Present,
//! Share, Open in the Drive). The pane has its own close and history, so
//! there is no Back and no side-panel toggle row here.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::{glyphs, typography};

use super::bar::Switch;
use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{DocModeIntent, Send, WorkspaceIntent};
use crate::drive::touch_target;
use crate::look;

const BAR_KEY: &str = "workspace-bar";

fn switch<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass, sw: &Switch<S>) -> El {
    let send = sw.send;
    let height = look::control_height(t, size).max(touch_target(t, size));
    let kind = |on: bool| {
        if on {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        }
    };
    let read = ButtonProps::new("workspace-mode-read", W::ModeRead.text(locale))
        .kind(kind(!sw.editing))
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, DocModeIntent::Read))
        .min_h(height);
    let edit = ButtonProps::new("workspace-mode", W::ModeEdit.text(locale))
        .kind(kind(sw.editing))
        .size(ButtonSize::Small)
        .disabled(!sw.can_edit)
        .view(t, move |s: &mut S| send(s, DocModeIntent::Edit))
        .min_h(height);
    row()
        .key("workspace-mode-group")
        .role("group")
        .label(W::Mode.text(locale))
        .gap(t.layout.space.xs)
        .center_y()
        .child(read)
        .child(edit)
}

fn more<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (send, open): (Send<S>, bool),
    layer: &mut Vec<El>,
) -> El {
    let l = doc.locale;
    let label = W::PaneMore.text(l);
    let trigger = IconButtonProps::new("workspace-more", &glyphs::MORE, label)
        .kind(IconButtonKind::Ghost)
        .expanded(open)
        .view(t, move |s: &mut S| send(s, WorkspaceIntent::ToggleMore));
    let item = |key: &str, word: W, intent: WorkspaceIntent| {
        MenuItem::new(key, word.text(l)).on_select(move |s: &mut S| send(s, intent.clone()))
    };
    let mut share =
        item("workspace-more-share", W::Share, WorkspaceIntent::Share).disabled(!doc.can_share);
    if !doc.can_share {
        share = share.description(W::ShareLevel.text(l));
    }
    Menu::new("workspace-more-menu", label, trigger)
        .open(open)
        .on_close(move |s: &mut S| send(s, WorkspaceIntent::ToggleMore))
        .item(item(
            "workspace-more-info",
            W::PaneInfo,
            WorkspaceIntent::ToggleDrawer,
        ))
        .item(item(
            "workspace-more-present",
            W::Present,
            WorkspaceIntent::Present,
        ))
        .item(share)
        .item(item(
            "workspace-more-drive",
            W::OpenInDrive,
            WorkspaceIntent::OpenInDrive,
        ))
        .build(t, layer)
}

pub(super) fn bar<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    (send, sw, open): (Send<S>, Option<Switch<S>>, bool),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let title = typography::item_title(t, size, doc.name.clone())
        .key("workspace-title")
        .role("heading")
        .level(1)
        .truncate();
    let mut top = row()
        .key("workspace-title-row")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(row().grow(1.0).shrink().min_w(s.none).child(title));
    if let Some(sw) = &sw {
        top = top.child(switch(t, doc.locale, size, sw));
    }
    let mut bar = col()
        .key(BAR_KEY)
        .role("toolbar")
        .label(W::Bar.text(doc.locale))
        .w_full()
        .px(s.sm)
        .py(s.xs)
        .gap(s.xs)
        .child(top.child(more(t, doc, (send, open), layer)));
    if sw.as_ref().is_some_and(|sw| !sw.can_edit) {
        bar = bar.child(
            typography::meta(t, size, W::EditLevel.text(doc.locale))
                .key("workspace-mode-reason")
                .w_full()
                .wrap(),
        );
    }
    bar
}
