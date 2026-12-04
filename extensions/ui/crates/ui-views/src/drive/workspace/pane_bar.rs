//! The document's bar in the working pane: one compact row with the title
//! and an overflow menu for the rest (Info, Present,
//! Share, Open in the Drive). The pane has its own close and history, so
//! there is no Back and no side-panel toggle row here.

use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};
use systemprompt_ui_components::{glyphs, typography};

use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{Send, WorkspaceIntent};

const BAR_KEY: &str = "workspace-bar";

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
        .on_close(move |s: &mut S| send(s, WorkspaceIntent::CloseMore))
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
    (send, open): (Send<S>, bool),
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let title = typography::item_title(t, size, doc.name.clone())
        .key("workspace-title")
        .role("heading")
        .level(1)
        .truncate();
    let top = row()
        .key("workspace-title-row")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(row().grow(1.0).shrink().min_w(s.none).child(title));
    col()
        .key(BAR_KEY)
        .role("toolbar")
        .label(W::Bar.text(doc.locale))
        .w_full()
        .min_h(size.bar_height(t))
        .px(s.sm)
        // Why: on a pointer the bar is one bar-height line (N9); the padding
        // is the touch size's.
        .py(if size.is_compact() { s.xs } else { s.none })
        .gap(s.xs)
        .child(top.child(more(t, doc, (send, open), layer)))
}
