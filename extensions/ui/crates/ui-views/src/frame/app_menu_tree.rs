//! The menu bar's menus under the app menu in the header's lead zone, off
//! a Mac, which keeps its own menu bar: one cascading item per menu,
//! opening its items beside it. A choice closes the app menu and sends the
//! item's intent.

use systemprompt_ui_components::menu::{MenuEntry, MenuItem};
use systemprompt_ui_components::shortcut::Platform;

use super::Dispatch;
use super::account_menu::MenuAccess;
use super::menubar::{MenuBarEntry, MenuBarItem, MenuId};
use super::menubar_view::{MenuBarAccess, WindowMenuBar};

fn leaf<S: 'static>(
    i: &MenuBarItem,
    menu: MenuAccess<S>,
    bar: MenuBarAccess<S>,
    send: Dispatch<S>,
) -> MenuItem {
    let mut entry = MenuItem::new(i.key.clone(), i.label.clone()).disabled(!i.enabled);
    if let Some(keys) = i.keybind_label(Platform::current()) {
        entry = entry.shortcut(keys);
    }
    if let Some(on) = i.checked {
        entry = entry.checked(on);
    }
    match i.intent.clone() {
        Some(intent) if i.enabled => entry.on_select(move |state: &mut S| {
            *bar(state) = None;
            *menu(state) = false;
            send(state, intent.clone());
        }),
        _ => entry,
    }
}

// Why: the open submenu is the bar's open menu, so one key says which menu
// is open whether its title or its cascade shows it.
pub(super) fn cascade<S: 'static>(
    bar: &WindowMenuBar<S>,
    menu: MenuAccess<S>,
    send: Dispatch<S>,
) -> Vec<MenuItem> {
    let access = bar.access;
    bar.model
        .menus
        .iter()
        .filter(|m| m.id != MenuId::App)
        .map(|m| {
            let key = m.id.key();
            let entries = m
                .entries
                .iter()
                .map(|e| match e {
                    MenuBarEntry::Item(i) => MenuEntry::Item(Box::new(leaf(i, menu, access, send))),
                    MenuBarEntry::Separator(k) => MenuEntry::Separator(k.clone()),
                })
                .collect();
            MenuItem::new(format!("menubar-{key}"), m.id.title_in(bar.model.locale))
                .submenu(entries, bar.open.as_deref() == Some(key))
                .on_submenu(move |state: &mut S, open: bool| {
                    let slot = access(state);
                    if open {
                        *slot = Some(key.to_owned());
                    } else if slot.as_deref() == Some(key) {
                        *slot = None;
                    }
                })
        })
        .collect()
}
