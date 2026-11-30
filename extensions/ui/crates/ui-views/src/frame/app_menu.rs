//! The app menu at the tab strip's leading edge: a new session, Home, every
//! destination the instance admits, and the project switcher where the host
//! wires one, each with its keys beside its name.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::shortcut::{self, Platform};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;

use super::tabs::{MenuAccess, TabStrip};
use super::titlebar::{control_size, sized};
use super::{Destination, Dispatch, FrameIntent, SizeClass, commands, strings};

fn keys(intent: &FrameIntent) -> Option<String> {
    commands::command(intent.command_id())
        .and_then(|c| c.keybind)
        .map(|spec| shortcut::format(spec, Platform::current()))
}

fn item<S: 'static>(
    key: &str,
    label: &str,
    glyph: &'static Icon,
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

// Why: the app's commands behind one icon: a new session, Home, every
// destination the instance admits, and the project switcher where the host
// wires one.
pub(super) fn app_menu<S: 'static>(
    t: &Tokens,
    strip: &TabStrip<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let access = strip.menu;
    let trigger = IconButtonProps::new("app-menu", &glyphs::MENU, strings::APP_MENU)
        .kind(IconButtonKind::Ghost)
        .size(control_size(size))
        .view(t, move |state: &mut S| {
            let open = access(state);
            *open = !*open;
        });
    let mut menu = Menu::new("app-menu-list", strings::APP_MENU, sized(trigger, t, size))
        .open(strip.menu_open)
        .on_close(move |state: &mut S| *access(state) = false)
        .item(item(
            "menu-new-session",
            strings::NEW_SESSION,
            &kit_glyphs::PLUS,
            FrameIntent::NewSession,
            access,
            send,
        ))
        .item(item(
            "menu-home",
            strings::HOME,
            &glyphs::GRID,
            FrameIntent::OpenHome,
            access,
            send,
        ));
    let open: Vec<&Destination> = strip
        .destinations
        .iter()
        .filter(|d| d.unavailable.is_none())
        .collect();
    if !open.is_empty() {
        menu = menu.separator("menu-destinations");
    }
    for d in open {
        let intent = FrameIntent::OpenDestination(d.id.clone());
        let key = format!("menu-destination-{}", d.id);
        menu = menu.item(item(&key, &d.label, d.icon, intent, access, send));
    }
    if strip.status.switcher.is_some() {
        menu = menu.separator("menu-project").item(item(
            "menu-switch-project",
            strings::SWITCH_PROJECT,
            &kit_glyphs::FOLDER,
            FrameIntent::OpenProjectSwitcher,
            access,
            send,
        ));
    }
    menu.build(t, layer)
}
