//! The one menu bar model both menu bars draw: the macOS bar the system
//! shows, and the in-app bar on Windows and Linux. Each menu lists its items
//! in order, each item names its command in the frame's command table, its
//! words, its keys from the same table, whether it can act now, its check
//! mark where it is one of a pair or a toggle, and the intent it sends. An
//! id the command table does not hold drops its item, so a command a host
//! cannot back is never listed.

use crate::frame::nav_strings::{NavWords, english};
use systemprompt_models::session::SessionId;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::shortcut::{self, Platform};

use super::menubar_items::{resolve, rows};
use super::{Destination, FrameIntent, FrameOffers};

/// The menus, in the order the bar sets them out. `App` is the macOS
/// application menu, which only the Mac bar has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuId {
    App,
    File,
    View,
    Go,
    Window,
    Help,
}

impl MenuId {
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::File => "file",
            Self::View => "view",
            Self::Go => "go",
            Self::Window => "window",
            Self::Help => "help",
        }
    }

    const fn words(self) -> NavWords {
        match self {
            Self::App => NavWords::MenuApp,
            Self::File => NavWords::MenuFile,
            Self::View => NavWords::MenuView,
            Self::Go => NavWords::MenuGo,
            Self::Window => NavWords::MenuWindow,
            Self::Help => NavWords::MenuHelp,
        }
    }

    #[must_use]
    pub const fn title(self) -> &'static str {
        english(self.words())
    }

    #[must_use]
    pub fn title_in(self, locale: Locale) -> &'static str {
        self.words().text(locale)
    }
}

/// Where the window can step to: back, forward, and a closed tab to reopen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct History {
    pub back: bool,
    pub forward: bool,
    pub reopen: bool,
}

/// Which sides are open, the sidebar and the working pane, for their
/// check marks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Panels {
    pub sidebar: bool,
    pub pane: bool,
}

/// What the menus read of the window:
///
/// its history, its sides, whether anyone is signed in, the open tab (Close tab
/// acts on it), the destinations listed (Go lists them, Settings goes where
/// the platform keeps it) and the language the menus speak.
#[derive(Debug, Clone, Copy)]
pub struct MenuBarState<'a> {
    pub history: History,
    pub panels: Panels,
    pub signed_in: bool,
    pub open_tab: Option<&'a SessionId>,
    pub destinations: &'a [Destination],
    pub locale: Locale,
}

/// One command in a menu. `key` is the element's key and the native
/// item's id: `menu-<id>`, with the destination or layout after it where
/// one command has several items.
#[derive(Debug, Clone, PartialEq)]
pub struct MenuBarItem {
    pub id: &'static str,
    pub key: String,
    pub label: String,
    pub keybind: Option<&'static str>,
    pub enabled: bool,
    pub checked: Option<bool>,
    pub intent: Option<FrameIntent>,
}

impl MenuBarItem {
    // Why: the keys as the platform writes them, right-aligned in the menu.
    #[must_use]
    pub fn keybind_label(&self, platform: Platform) -> Option<String> {
        self.keybind.map(|spec| shortcut::format(spec, platform))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuBarEntry {
    Item(MenuBarItem),
    Separator(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuBarMenu {
    pub id: MenuId,
    pub entries: Vec<MenuBarEntry>,
}

impl MenuBarMenu {
    pub fn items(&self) -> impl Iterator<Item = &MenuBarItem> {
        self.entries.iter().filter_map(|e| match e {
            MenuBarEntry::Item(item) => Some(item),
            MenuBarEntry::Separator(_) => None,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MenuBarModel {
    pub menus: Vec<MenuBarMenu>,
    pub locale: Locale,
}

impl MenuBarModel {
    #[must_use]
    pub fn menu(&self, id: MenuId) -> Option<&MenuBarMenu> {
        self.menus.iter().find(|m| m.id == id)
    }

    #[must_use]
    pub fn item(&self, key: &str) -> Option<&MenuBarItem> {
        self.menus
            .iter()
            .flat_map(MenuBarMenu::items)
            .find(|i| i.key == key)
    }

    // Why: Left and Right step between the bar's menus, wrapping, from the
    // open one; the macOS application menu is the system's, never stepped to.
    #[must_use]
    pub fn step(&self, from: &str, forward: bool) -> Option<MenuId> {
        let titled: Vec<MenuId> = self
            .menus
            .iter()
            .map(|m| m.id)
            .filter(|id| *id != MenuId::App)
            .collect();
        let at = titled.iter().position(|id| id.key() == from)?;
        let n = titled.len();
        let next = if forward {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        titled.get(next).copied()
    }
}

#[must_use]
pub fn menu_bar_model(
    state: &MenuBarState<'_>,
    offers: FrameOffers,
    platform: Platform,
) -> MenuBarModel {
    let mac = platform == Platform::Mac;
    let order = [
        MenuId::App,
        MenuId::File,
        MenuId::View,
        MenuId::Go,
        MenuId::Window,
        MenuId::Help,
    ];
    let menus = order
        .into_iter()
        .map(|id| {
            let mut lines = Vec::new();
            for row in rows(id, mac, state.locale) {
                lines.extend(resolve(row, state, offers));
            }
            MenuBarMenu {
                id,
                entries: tidy(id, lines),
            }
        })
        .filter(|m| m.items().next().is_some())
        .collect();
    MenuBarModel {
        menus,
        locale: state.locale,
    }
}

// Why: a separator only between two items: none leading, trailing or
// doubled where the items around it were left out.
fn tidy(id: MenuId, lines: Vec<Option<MenuBarItem>>) -> Vec<MenuBarEntry> {
    let mut entries: Vec<MenuBarEntry> = Vec::new();
    for line in lines {
        match line {
            Some(item) => entries.push(MenuBarEntry::Item(item)),
            None if matches!(entries.last(), Some(MenuBarEntry::Item(_))) => {
                entries.push(MenuBarEntry::Separator(format!(
                    "menu-{}-separator-{}",
                    id.key(),
                    entries.len()
                )));
            },
            None => {},
        }
    }
    if matches!(entries.last(), Some(MenuBarEntry::Separator(_))) {
        entries.pop();
    }
    entries
}
