//! The app menu at the tab strip's leading edge: a new session, Home, every
//! destination listed (one with something waiting carries its count and the
//! waiting dot; one the instance refuses is disabled with its reason under
//! its name), and the project switcher where the host wires one, each with
//! its keys beside its name.

use systemprompt_ui_components::glyphs;
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::shortcut::{self, Platform};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon, el};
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

// Why: the destination's row as the sidebar's foot draws it (N11): its
// count in its name and the accent dot while something waits, and a refused
// one present but disabled, saying why.
fn destination<S: 'static>(
    t: &Tokens,
    d: &Destination,
    access: MenuAccess<S>,
    send: Dispatch<S>,
) -> MenuItem {
    let key = format!("menu-destination-{}", d.id);
    let off = d.unavailable.as_deref();
    let waiting = d.count.filter(|n| *n > 0 && off.is_none());
    let name = waiting.map_or_else(|| d.label.clone(), |n| strings::count(&d.label, n));
    let intent = FrameIntent::OpenDestination(d.id.clone());
    let row = match off {
        Some(why) => MenuItem::new(key, name)
            .icon(d.icon)
            .description(why)
            .disabled(true),
        None => item(&key, &name, d.icon, intent, access, send),
    };
    let row = match commands::destination_key(&d.id) {
        Some(spec) => row.shortcut(shortcut::format(spec, Platform::current())),
        None => row,
    };
    if waiting.is_none() {
        return row;
    }
    let s = &t.layout.space;
    row.lead(
        el().key("waiting")
            .size(s.xs, s.xs)
            .radius(t.layout.radius_full)
            .fill(t.kit.c.icon_accent)
            .a11y_hidden(),
    )
}

// Why: the app's commands behind one icon: a new session, Home, every
// destination listed, and the project switcher where the host wires one.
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
    if !strip.destinations.is_empty() {
        menu = menu.separator("menu-destinations");
    }
    for d in strip.destinations {
        menu = menu.item(destination(t, d, access, send));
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
