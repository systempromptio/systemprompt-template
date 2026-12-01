//! The in-app menu bar on Windows and Linux, drawn from the one
//! menu bar model: a row of menu titles, each opening its menu on the
//! kit's menu with every item's keys right-aligned, its check mark where it
//! has one, and a disabled item inert. A choice sends the item's intent
//! through the host's [`Dispatch`] and closes the menu. The open menu's
//! key (`file`, `view`, ...) is the host's, reached through a lens.

use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::shortcut::Platform;
use systemprompt_ui_components::surface::{self, Material};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row, text};
use systemprompt_ui_components::typography::TextRole;

use super::menubar::{MenuBarEntry, MenuBarItem, MenuBarMenu, MenuBarModel, MenuId};
use super::{Dispatch, SizeClass, hit_target, menubar_strings as words, title_bar_height};

/// How the bar reaches the open menu's key in the host's state.
pub type MenuBarAccess<S> = fn(&mut S) -> &mut Option<String>;

/// The menu bar as the window carries it: its titles in the title bar's
/// row where `titles` (a Wide window), otherwise its menus cascading from
/// the app menu in the sidebar's head. `open` is the open menu's key,
/// reached through `access`.
pub struct WindowMenuBar<S> {
    pub model: MenuBarModel,
    pub open: Option<String>,
    pub access: MenuBarAccess<S>,
    pub titles: bool,
}

fn item<S: 'static>(i: &MenuBarItem, access: MenuBarAccess<S>, send: Dispatch<S>) -> MenuItem {
    let mut entry = MenuItem::new(i.key.clone(), i.label.clone()).disabled(!i.enabled);
    if let Some(keys) = i.keybind_label(Platform::Other) {
        entry = entry.shortcut(keys);
    }
    if let Some(on) = i.checked {
        entry = entry.checked(on);
    }
    match i.intent.clone() {
        Some(intent) if i.enabled => entry.on_select(move |state: &mut S| {
            *access(state) = None;
            send(state, intent.clone());
        }),
        _ => entry,
    }
}

// Why: a title opens its menu and closes it again; another menu open is
// replaced, as a press on a second title in a Windows bar does.
fn title<S: 'static>(
    t: &Tokens,
    id: MenuId,
    open: bool,
    size: SizeClass,
    access: MenuBarAccess<S>,
) -> El {
    let k = &t.kit;
    let s = &t.layout.space;
    let name = id.title();
    let trigger = row()
        .key(format!("menubar-{}", id.key()))
        .role("button")
        .label(name)
        .expanded(open)
        .min_h(hit_target(t, size))
        .px(s.xs)
        .center_y()
        .radius(t.layout.control_radius)
        .child(
            text(name.to_owned())
                .font(TextRole::Body.style(t, size))
                .color(k.c.text_base)
                .a11y_hidden(),
        );
    k.interactive(trigger.focusable(true))
        .focus_ring(s.xxs, -s.xxs, k.c.border_focus)
        .on_press(move |state: &mut S| {
            let slot = access(state);
            *slot = if slot.as_deref() == Some(id.key()) {
                None
            } else {
                Some(id.key().to_owned())
            };
        })
}

fn menu<S: 'static>(
    t: &Tokens,
    m: &MenuBarMenu,
    bar: &WindowMenuBar<S>,
    (size, send): (SizeClass, Dispatch<S>),
    layer: &mut Vec<El>,
) -> El {
    let access = bar.access;
    let is_open = bar.open.as_deref() == Some(m.id.key());
    let trigger = title(t, m.id, is_open, size, access);
    let mut list = Menu::new(
        format!("menubar-{}-list", m.id.key()),
        m.id.title(),
        trigger,
    )
    .open(is_open)
    .on_close(move |state: &mut S| *access(state) = None);
    for entry in &m.entries {
        list = match entry {
            MenuBarEntry::Item(i) => list.item(item(i, access, send)),
            MenuBarEntry::Separator(key) => list.separator(key.clone()),
        };
    }
    list.build(t, layer)
}

/// The bar's titles, the macOS application menu left out (it is the
/// system's), each menu's list in `layer`; `bar.open` is the open menu's
/// key.
pub fn menu_bar<S: 'static>(
    t: &Tokens,
    bar: &WindowMenuBar<S>,
    size: SizeClass,
    send: Dispatch<S>,
    layer: &mut Vec<El>,
) -> El {
    let s = &t.layout.space;
    let mut titles = row()
        .key("menubar")
        .role("menubar")
        .label(words::MENU_BAR)
        .h(title_bar_height(t))
        .px(s.xs)
        .gap(s.xxs)
        .center_y()
        .focus_group();
    for m in bar.model.menus.iter().filter(|m| m.id != MenuId::App) {
        titles = titles.child(menu(t, m, bar, (size, send), layer));
    }
    // Why: the titles sit in the title bar's row, on its material (N5).
    surface::material(t, titles, Material::Chrome)
}
