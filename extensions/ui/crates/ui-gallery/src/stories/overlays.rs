//! Dialogs, popovers, tooltips, menus and toasts, each mounted over a page.

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::feedback::Tone;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::popover::{Placement, Popover};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, text};
use systemprompt_ui_components::theme::rune_kit::{Button, root};
use systemprompt_ui_components::toast::{Toast, ToastRegion};
use systemprompt_ui_components::tooltip::Tooltip;

use crate::story::{Gallery, Story, ignore, page, page_with};

fn trigger(t: &Tokens, label: &str, key: &str) -> El {
    Button::new(label.to_owned())
        .build(&t.kit)
        .key(key.to_owned())
}

// Why: a bare text has no ink of its own; body copy takes the kit's.
fn body(t: &Tokens, copy: &str, key: &str) -> El {
    text(copy.to_owned())
        .key(key.to_owned())
        .font(t.kit.ty.ui)
        .color(t.kit.c.text_base)
}

fn dialog(t: &Tokens, actions: bool, busy: bool) -> El {
    let mut layer = Vec::new();
    let mut dialog = Dialog::new("confirm", "Delete this session?")
        .description("Its transcript is removed from this machine.")
        .open(true)
        .close_label("Close")
        .close_disabled(busy)
        .on_close(ignore)
        .child(body(t, "The session has 12 turns.", "detail"));
    if actions {
        dialog = dialog
            .action(DialogAction::new("cancel", "Cancel").on_press(ignore))
            .action(
                DialogAction::new("delete", "Delete")
                    .kind(ActionKind::Danger)
                    .busy(busy),
            );
    }
    dialog.build(t, &mut layer);
    page_with(t, trigger(t, "Delete session", "trigger"), layer)
}

fn popover(t: &Tokens, open: bool, placement: Placement) -> El {
    let mut layer = Vec::new();
    let el = Popover::new("info", trigger(t, "Details", "details"))
        .title("Session details")
        .child(body(t, "Started 2 hours ago", "started"))
        .open(open)
        .placement(placement)
        .on_close(ignore)
        .build(t, &mut layer);
    page_with(t, col().w_full().h_full().center().child(el), layer)
}

fn menu(t: &Tokens, extra: fn(Menu) -> Menu) -> El {
    let mut layer = Vec::new();
    let menu = Menu::new("actions", "Session actions", trigger(t, "More", "more")).item(
        MenuItem::new("rename", "Rename")
            .shortcut("F2")
            .on_select(ignore),
    );
    let el = extra(menu).open(true).on_close(ignore).build(t, &mut layer);
    page_with(t, el, layer)
}

fn saved(t: &Tokens) -> El {
    Toast::new("saved", Tone::Success, "Saved")
        .description("All changes are on disk.")
        .action("Undo", |_: &mut Gallery, _| {})
        .on_close(ignore)
        .build(t)
}

fn toasts(t: &Tokens, region: ToastRegion) -> El {
    root(page(t, col()), [region.build(t)])
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "dialog/open",
        "Dialog",
        "confirm-dialog",
        "An open modal dialog with its title, description and close button.",
        |t, _| dialog(t, false, false)
    ),
    story!(
        "dialog/actions",
        "Dialog, actions",
        "confirm-dialog",
        "An open dialog with a cancel and a danger action; focus stays inside it.",
        |t, _| dialog(t, true, false)
    ),
    story!(
        "dialog/busy",
        "Dialog, busy",
        "delete",
        "While saving the action is busy and disabled and the close button is disabled.",
        |t, _| dialog(t, true, true)
    ),
    story!(
        "popover/closed",
        "Popover, closed",
        "details",
        "A closed popover: only its trigger, collapsed, the one Tab stop.",
        |t, _| popover(t, false, Placement::Bottom)
    ),
    story!(
        "popover/open",
        "Popover",
        "details",
        "An open popover below its trigger, the trigger expanded.",
        |t, _| popover(t, true, Placement::Bottom)
    ),
    story!(
        "popover/top",
        "Popover, top",
        "details",
        "An open popover placed above its trigger.",
        |t, _| popover(t, true, Placement::Top)
    ),
    story!(
        "popover/left",
        "Popover, left",
        "details",
        "An open popover placed left of its trigger.",
        |t, _| popover(t, true, Placement::Left)
    ),
    story!(
        "popover/bottom-end",
        "Popover, bottom end",
        "details",
        "An open popover below its trigger, aligned to the trigger's end.",
        |t, _| popover(t, true, Placement::BottomEnd)
    ),
    story!(
        "tooltip/shown",
        "Tooltip",
        "save",
        "A shown tooltip that names what its trigger does.",
        |t, _| {
            let mut layer = Vec::new();
            let el = Tooltip::new(
                "save-tip",
                trigger(t, "Save", "save"),
                "Save the session (Ctrl+S)",
            )
            .open(true)
            .build(t, &mut layer);
            page_with(t, el, layer)
        }
    ),
    story!(
        "menu/open",
        "Menu",
        "rename",
        "An open menu with one item and its shortcut.",
        |t, _| menu(t, |m| m)
    ),
    story!(
        "menu/checked",
        "Menu, checked item",
        "pin",
        "A menu item that is on says checked.",
        |t, _| menu(t, |m| m.item(MenuItem::new("pin", "Pinned").checked(true)))
    ),
    story!(
        "menu/disabled",
        "Menu, disabled item",
        "archive",
        "A disabled menu item says disabled.",
        |t, _| menu(t, |m| m
            .item(MenuItem::new("archive", "Archive").disabled(true)))
    ),
    story!(
        "menu/danger",
        "Menu, danger item",
        "delete",
        "A danger item is an ordinary enabled item to readers.",
        |t, _| menu(t, |m| m
            .item(MenuItem::new("delete", "Delete").danger(true)))
    ),
    story!(
        "menu/separator",
        "Menu, separator",
        "delete",
        "A keyed separator between two groups; Rune keeps it out of the accessibility tree.",
        |t, _| menu(t, |m| m
            .separator("danger-sep")
            .item(MenuItem::new("delete", "Delete").danger(true)))
    ),
    story!(
        "toast/default",
        "Toast",
        "saved",
        "One toast with a description, an action and a close button.",
        |t, _| toasts(t, ToastRegion::new("Notifications").toast(saved(t)))
    ),
    story!(
        "toast/region",
        "Toast region",
        "lost",
        "A region holding two toasts, newest last.",
        |t, _| toasts(
            t,
            ToastRegion::new("Notifications")
                .toast(saved(t))
                .toast(Toast::new("lost", Tone::Danger, "Connection lost").build(t))
        )
    ),
];
