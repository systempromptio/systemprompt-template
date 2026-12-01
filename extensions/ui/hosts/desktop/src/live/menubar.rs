//! The menu bar from the one model in `frame`: the macOS bar's native
//! items, the in-app titles on Windows and Linux in the title bar at Wide
//! (cascading from the sidebar's app menu when narrower), the keys that move
//! between its menus, and a choice run as its item's intent through the same
//! handler every control uses.

use systemprompt_ui_views::components::glyphs;
use systemprompt_ui_views::components::shortcut::Platform;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, MenuItem, Shortcut, Tx};
use systemprompt_ui_views::frame::{
    self, Destination, FrameOffers, MenuBarEntry, MenuBarModel, MenuBarState, MenuId, Panels,
    SizeClass, WindowMenuBar, destination_keys, menu_bar_model,
};

use super::{LiveApp, intents};

const ABOUT: &str = "menu-About";

fn slot(app: &mut LiveApp) -> &mut Option<String> {
    &mut app.menubar
}

fn state<'a>(app: &'a LiveApp, destinations: &'a [Destination]) -> MenuBarState<'a> {
    MenuBarState {
        history: frame::History {
            back: app.history.behind() > 0,
            forward: app.history.ahead() > 0,
            reopen: app.can_reopen_tab(),
        },
        panels: Panels {
            sidebar: app.work.sidebar.open,
            pane: app.work.side.open,
        },
        signed_in: !app.needs_sign_in(),
        open_tab: app.current(),
        destinations,
    }
}

/// The menu bar as this window stands now.
#[must_use]
pub fn model(
    app: &LiveApp,
    destinations: &[Destination],
    offers: FrameOffers,
    platform: Platform,
) -> MenuBarModel {
    menu_bar_model(&state(app, destinations), offers, platform)
}

// Why: a chosen item is read again from the window as it is at the press,
// so a native item made at launch acts on the tab open now and never on a
// destination the instance has since refused.
pub fn choose(app: &mut LiveApp, key: &str) {
    app.menubar = None;
    let listed = app.destinations();
    let intent = model(app, &listed, FrameOffers::ALL, Platform::current())
        .item(key)
        .filter(|item| item.enabled)
        .and_then(|item| item.intent.clone());
    match intent {
        Some(intent) => intents::frame(app, intent),
        None => tracing::info!(item = key, "a menu item that cannot act now was chosen"),
    }
}

fn about(app: &mut LiveApp, _: &mut Tx) {
    choose(app, ABOUT);
}

// Why: the native bar is made once at launch, before any destination is
// listed, so it names every destination that has a key; a press reads the
// window again (`choose`), and one the instance refuses does nothing.
fn launch_destinations() -> Vec<Destination> {
    destination_keys()
        .iter()
        .map(|d| Destination {
            id: d.id.to_owned(),
            label: d.label.to_owned(),
            icon: &glyphs::GRID,
            count: None,
            selected: false,
            unavailable: None,
        })
        .collect()
}

fn native(menu: MenuId, entry: &MenuBarEntry) -> MenuItem<LiveApp> {
    let item = match entry {
        MenuBarEntry::Separator(_) => MenuItem::separator(),
        MenuBarEntry::Item(i) if i.key == ABOUT && menu == MenuId::App => {
            return MenuItem::about(i.label.clone(), about);
        },
        MenuBarEntry::Item(i) => {
            let key = i.key.clone();
            let item =
                MenuItem::with_action(i.label.clone(), move |app: &mut LiveApp, _: &mut Tx| {
                    choose(app, &key);
                })
                .id(i.key.clone());
            match i.keybind.and_then(|spec| spec.parse::<Shortcut>().ok()) {
                Some(keys) => item.key_equivalent(keys),
                None => item,
            }
        },
    };
    match menu {
        MenuId::App => item,
        other => item.menu(other.title()),
    }
}

// Why: the macOS bar, each item with its id `menu-<command>`, in its
// menu with its key as the equivalent; the application menu's items go
// where Rune puts app items, About in place of the system's.
#[must_use]
pub fn native_items() -> Vec<MenuItem<LiveApp>> {
    let listed = launch_destinations();
    let launch = MenuBarState {
        history: frame::History {
            back: true,
            forward: true,
            reopen: true,
        },
        panels: Panels::default(),
        signed_in: true,
        open_tab: None,
        destinations: &listed,
    };
    let bar = menu_bar_model(&launch, FrameOffers::ALL, Platform::Mac);
    bar.menus
        .iter()
        .flat_map(|menu| menu.entries.iter().map(|entry| native(menu.id, entry)))
        .collect()
}

// Why: a Mac has the system's bar; elsewhere the titles share the title
// bar's row only at Wide, where the session header keeps its room. At
// Regular the app menu in the sidebar's head holds the commands instead.
fn drawn(size: SizeClass) -> bool {
    Platform::current() != Platform::Mac && matches!(size, SizeClass::Wide)
}

/// The menu bar as the window carries it, off a Mac (which has the
/// system's): its titles in the title bar at Wide, its menus cascading
/// from the sidebar's app menu otherwise.
#[must_use]
pub fn window_bar(
    app: &LiveApp,
    destinations: &[Destination],
    offers: FrameOffers,
    size: SizeClass,
) -> Option<WindowMenuBar<LiveApp>> {
    (Platform::current() != Platform::Mac).then(|| WindowMenuBar {
        model: model(app, destinations, offers, Platform::Other),
        open: app.menubar.clone(),
        access: slot,
        titles: drawn(size),
    })
}

fn step(app: &mut LiveApp, forward: bool) -> bool {
    let Some(open) = app.menubar.clone() else {
        return false;
    };
    let listed = app.destinations();
    let next = model(app, &listed, FrameOffers::ALL, Platform::Other).step(&open, forward);
    next.is_some_and(|id| {
        app.menubar = Some(id.key().to_owned());
        true
    })
}

// Why: the bar's keys, as a Windows menu bar takes them: F10 opens File
// and closes the bar again, Left and Right move between open menus, and
// Escape closes the one open.
pub fn key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    let m = &ev.mods;
    let plain = !(m.cmd || m.ctrl || m.alt || m.shift);
    match &ev.key {
        Key::Function(10) if plain && drawn(SizeClass::from_width(app.window.frame.width)) => {
            if app.menubar.take().is_none() {
                app.menubar = Some(MenuId::File.key().to_owned());
            }
            true
        },
        Key::Left if plain => step(app, false),
        Key::Right if plain => step(app, true),
        Key::Escape if app.menubar.is_some() => {
            app.menubar = None;
            true
        },
        _ => false,
    }
}
