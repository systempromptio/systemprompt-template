//! The session menu on a session's row, its header and its row among the
//! sidebar's open sessions: the kit's menu, anchored to its trigger and kept
//! inside the window (N8), with Rename, Compact and Delete, and on an open
//! session Close and Close others above them.
//! Delete asks first in the kit's dialog, naming the session; the host
//! holds which menu is open and which session waits on the confirmation.

use systemprompt_screens::store::SessionId;
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::popover::Placement;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, edit_strings, strings};

/// What a session menu asks of the host for one session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionMenuAction {
    Rename,
    Compact,
    Delete,
}

/// How a session menu reaches the key of the open menu in the host's
/// state; `None` while every menu is shut.
pub type SessionMenuAccess<S> = fn(&mut S) -> &mut Option<String>;

/// The key of the session menu that is open, and the lens its triggers,
/// its choices and Escape set.
pub struct SessionMenu<'a, S> {
    pub open: Option<&'a str>,
    pub access: SessionMenuAccess<S>,
}

impl<S> Clone for SessionMenu<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for SessionMenu<'_, S> {}

/// Where a session menu is anchored: its key names the place and the
/// session, so the row's, the header's and the open session's menus open
/// one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPlace {
    Row,
    Header,
    Open,
}

impl MenuPlace {
    #[must_use]
    pub fn key(self, id: &SessionId) -> String {
        let place = match self {
            Self::Row => "row",
            Self::Header => "header",
            Self::Open => "open",
        };
        format!("session-menu-{place}-{}", id.as_ref())
    }
}

pub(crate) fn menu_choice<S: 'static>(
    key: String,
    label: &str,
    intent: FrameIntent,
    access: SessionMenuAccess<S>,
    send: Dispatch<S>,
) -> MenuItem {
    MenuItem::new(key, label).on_select(move |state: &mut S| {
        *access(state) = None;
        send(state, intent.clone());
    })
}

// Why: a `quiet` trigger shows on hover and focus of its row as an open
// session's close does, and stays shown while its menu is open.
pub(crate) fn menu_trigger<S: 'static>(
    t: &Tokens,
    key: &str,
    menu: SessionMenu<'_, S>,
    size: SizeClass,
    quiet: bool,
) -> El {
    let access = menu.access;
    let open = menu.open == Some(key);
    let own = key.to_owned();
    let button = IconButtonProps::new(
        format!("{key}-button"),
        &glyphs::MORE,
        strings::SESSION_MENU,
    )
    .kind(IconButtonKind::Ghost)
    .size(control_size(size))
    .expanded(open)
    .view(t, move |state: &mut S| toggle_menu(access(state), &own));
    let button = sized(button, t, size).help(strings::SESSION_MENU);
    if quiet && !open {
        button.group_opacity(0.0, 1.0)
    } else {
        button
    }
}

pub(crate) fn toggle_menu(slot: &mut Option<String>, key: &str) {
    *slot = if slot.as_deref() == Some(key) {
        None
    } else {
        Some(key.to_owned())
    };
}

// Why: `lead` carries the items a place adds above the session's own (an
// open session's Close and Close others).
/// Where a session menu opens: its place, the session, the trigger it
/// anchors to, and the choices that lead it.
pub(crate) struct MenuAt<'a> {
    pub place: MenuPlace,
    pub id: &'a SessionId,
    pub trigger: El,
    pub lead: Vec<MenuItem>,
}

/// An open session's row in the sidebar, and whether others stand beside it.
pub(crate) struct OpenRow<'a> {
    pub id: &'a SessionId,
    pub drawn: El,
    pub others: bool,
}

pub(crate) fn session_menu_at<S: 'static>(
    t: &Tokens,
    at: MenuAt<'_>,
    menu: SessionMenu<'_, S>,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let MenuAt {
        place,
        id,
        trigger,
        lead,
    } = at;
    let key = place.key(id);
    let access = menu.access;
    let ask = |action| FrameIntent::SessionAction(id.clone(), action);
    let mut built = Menu::new(key.clone(), strings::SESSION_MENU, trigger)
        .open(menu.open == Some(key.as_str()))
        .placement(Placement::BottomEnd)
        .on_close(move |state: &mut S| *access(state) = None);
    let had_lead = !lead.is_empty();
    for item in lead {
        built = built.item(item);
    }
    if had_lead {
        built = built.separator(format!("{key}-lead-end"));
    }
    built
        .item(menu_choice(
            format!("{key}-rename"),
            edit_strings::MENU_RENAME,
            ask(SessionMenuAction::Rename),
            access,
            send,
        ))
        .item(menu_choice(
            format!("{key}-compact"),
            strings::MENU_COMPACT,
            ask(SessionMenuAction::Compact),
            access,
            send,
        ))
        .separator(format!("{key}-end"))
        .item(
            menu_choice(
                format!("{key}-delete"),
                strings::MENU_DELETE,
                ask(SessionMenuAction::Delete),
                access,
                send,
            )
            .danger(true),
        )
        .build(t, layer)
}

// Why: an open session's menu opens on a secondary press over its row in
// the sidebar, with Close and, beside other open sessions, Close others
// above the session's own items.
pub(crate) fn open_menu<S: 'static>(
    t: &Tokens,
    row: OpenRow<'_>,
    menu: SessionMenu<'_, S>,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let OpenRow {
        id,
        drawn: open,
        others,
    } = row;
    let key = MenuPlace::Open.key(id);
    let access = menu.access;
    let own = key.clone();
    let open = open.on_secondary_press(move |state: &mut S, _, _| toggle_menu(access(state), &own));
    let mut lead = vec![menu_choice(
        format!("{key}-close"),
        strings::MENU_CLOSE,
        FrameIntent::CloseTab(id.clone()),
        access,
        send,
    )];
    if others {
        lead.push(menu_choice(
            format!("{key}-close-others"),
            strings::MENU_CLOSE_OTHERS,
            FrameIntent::CloseOtherTabs(id.clone()),
            access,
            send,
        ));
    }
    let at = MenuAt {
        place: MenuPlace::Open,
        id,
        trigger: open,
        lead,
    };
    session_menu_at(t, at, menu, send, layer)
}

// Why: Cancel takes focus first, as a destructive confirm's does, so a
// stray Enter keeps the session; an absent or blank title reads as untitled.
pub fn delete_dialog<S: 'static>(
    t: &Tokens,
    asking: bool,
    title: Option<&str>,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) {
    let title = title
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(strings::UNTITLED);
    Dialog::new("delete-session", strings::delete_session(title))
        .open(asking)
        .description(strings::DELETE_SESSION_BODY)
        .on_close(move |state: &mut S| send(state, FrameIntent::CancelDelete))
        .action(
            DialogAction::new("delete-session-cancel", strings::CANCEL)
                .on_press(move |state: &mut S| send(state, FrameIntent::CancelDelete)),
        )
        .action(
            DialogAction::new("delete-session-confirm", strings::MENU_DELETE)
                .kind(ActionKind::Danger)
                .on_press(move |state: &mut S| send(state, FrameIntent::ConfirmDelete)),
        )
        .build(t, layer);
}
