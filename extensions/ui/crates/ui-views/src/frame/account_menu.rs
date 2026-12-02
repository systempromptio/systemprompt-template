//! The account menu at the sidebar's foot: the instance control opens the
//! kit's menu, anchored to it and kept inside the window (N8), with
//! Settings (the account section), Switch instance and Sign out. A choice
//! closes the menu and hands the host the frame intent its own control
//! sends; Escape closes it and the kit's menu hands focus back to the
//! control.

use crate::frame::strings::FrameWords;
use systemprompt_screens::governance::Fix;
use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::popover::Placement;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::status::account_row;
use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, TitleBarStatus, strings};

/// How a menu reaches its open state in the host's state.
pub type MenuAccess<S> = fn(&mut S) -> &mut bool;

/// Whether the account menu is open, and the lens to the flag in the
/// host's state that its trigger, its choices and Escape set.
#[derive(Debug)]
pub struct AccountMenu<S> {
    pub open: bool,
    pub access: MenuAccess<S>,
}

impl<S> Clone for AccountMenu<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for AccountMenu<S> {}

fn choice<S: 'static>(
    key: &str,
    label: &str,
    intent: FrameIntent,
    access: MenuAccess<S>,
    send: Dispatch<S>,
) -> MenuItem {
    MenuItem::new(key, label).on_select(move |state: &mut S| {
        *access(state) = false;
        send(state, intent.clone());
    })
}

// Why: Settings opens the account section, as the instance control did;
// Switch instance is the sign-in at the instance step, as Settings' own
// Switch instance is.
pub(crate) fn account_with_menu<S: 'static>(
    t: &Tokens,
    status: &TitleBarStatus<'_>,
    menu: AccountMenu<S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let access = menu.access;
    let locale = status.locale;
    let instance = status.instance.map(|name| {
        let name = strings::instance(locale, name);
        let trigger = IconButtonProps::new("instance", &glyphs::SHIELD_CHECK, name)
            .kind(IconButtonKind::Ghost)
            .size(control_size(size))
            .view(t, move |state: &mut S| {
                let open = access(state);
                *open = !*open;
            });
        Menu::new(
            "account-menu",
            FrameWords::AccountMenu.text(locale),
            sized(trigger, t, size),
        )
        .open(menu.open)
        .placement(Placement::TopStart)
        .on_close(move |state: &mut S| *access(state) = false)
        .item(choice(
            "account-settings",
            FrameWords::MenuSettings.text(locale),
            FrameIntent::OpenInstance,
            access,
            send,
        ))
        .item(choice(
            "account-switch",
            FrameWords::MenuSwitchInstance.text(locale),
            FrameIntent::FixSync(Fix::SignIn),
            access,
            send,
        ))
        .separator("account-menu-end")
        .item(
            choice(
                "account-sign-out",
                FrameWords::MenuSignOut.text(locale),
                FrameIntent::SignOut,
                access,
                send,
            )
            .danger(true),
        )
        .build(t, layer)
    });
    account_row(t, size, status, instance)
}
