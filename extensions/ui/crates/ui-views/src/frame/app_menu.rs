//! The one app menu, in the header row's lead zone (in the drawer's head at
//! Compact): Search sessions, Reopen closed tab while a closed session
//! waits, the menu bar's menus (File, View, Go, Window, Help) as cascading
//! submenus off a Mac, then About and Quit, each with its keys beside its
//! name. No row of menu titles is drawn at any width.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::shortcut::{self, Platform};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::account_menu::MenuAccess;
use super::app_menu_tree::cascade;
use super::menubar_view::WindowMenuBar;
use super::titlebar::{control_size, sized};
use super::{Dispatch, FrameIntent, SizeClass, commands, hit_target, nav_strings as nav};

/// The app menu as the host wires it: whether it is `open` and the lens
/// to that state, whether a closed session waits to be reopened, and the
/// menu bar whose menus cascade from it, off a Mac.
#[derive(Debug)]
pub struct AppMenu<S> {
    pub open: bool,
    pub access: MenuAccess<S>,
    pub reopen_closed: bool,
    pub bar: Option<WindowMenuBar<S>>,
}

fn keys(intent: &FrameIntent) -> Option<String> {
    commands::command(intent.command_id())
        .and_then(|c| c.keybind)
        .map(|spec| shortcut::format(spec, Platform::current()))
}

fn item<S: 'static>(
    (key, label, glyph): (&str, &str, &'static Icon),
    intent: FrameIntent,
    access: MenuAccess<S>,
    send: Dispatch<S>,
) -> MenuItem {
    let shortcut = keys(&intent);
    let item = MenuItem::new(key, label)
        .icon(glyph)
        .on_select(move |state: &mut S| {
            *access(state) = false;
            send(state, intent.clone());
        });
    match shortcut {
        Some(binding) => item.shortcut(binding),
        None => item,
    }
}

// Why: the commands no control in the window draws behind one icon; the
// menu bar's menus cascade from here, since no title row is drawn.
pub(super) fn app_menu<S: 'static>(
    t: &Tokens,
    menu: &AppMenu<S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let access = menu.access;
    let trigger = IconButtonProps::new("app-menu", &glyphs::MENU, nav::APP_MENU)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            let open = access(state);
            *open = !*open;
        });
    let mut list = Menu::new("app-menu-list", nav::APP_MENU, sized(trigger, t, size))
        .open(menu.open)
        .on_close(move |state: &mut S| *access(state) = false)
        .row_height(size.is_compact().then(|| hit_target(t, size)))
        .item(item(
            (
                "app-menu-search-sessions",
                nav::CMD_SEARCH_SESSIONS,
                &kit_glyphs::SEARCH,
            ),
            FrameIntent::SearchSessions,
            access,
            send,
        ));
    if menu.reopen_closed {
        list = list.item(item(
            ("app-menu-reopen-tab", nav::CMD_REOPEN_TAB, &glyphs::REFRESH),
            FrameIntent::ReopenClosedSession,
            access,
            send,
        ));
    }
    if let Some(bar) = menu.bar.as_ref() {
        list = list.separator("app-menu-bar");
        for entry in cascade(bar, access, send) {
            list = list.item(entry);
        }
    }
    list.separator("app-menu-app")
        .item(item(
            ("app-menu-about", nav::CMD_ABOUT, &glyphs::MONITOR),
            FrameIntent::About,
            access,
            send,
        ))
        .item(item(
            ("app-menu-quit", nav::CMD_QUIT, &kit_glyphs::CLOSE),
            FrameIntent::Quit,
            access,
            send,
        ))
        .build(t, layer)
}
