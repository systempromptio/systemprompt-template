//! The application menu as data: the menus, their entries in order and the
//! command each entry runs. `menu_bar` turns it into the toolkit's menus.
//!
//! macOS shows it as the menu bar, with the first menu under the app's name;
//! the other systems keep it without showing it, and the window's own
//! controls cover the same commands there.

/// What an entry runs when it is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    About,
    Settings,
    Hide,
    HideOthers,
    ShowAll,
    Quit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Minimize,
    Zoom,
    ShowMainWindow,
}

/// One line of a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Command {
        label: String,
        command: Command,
    },
    /// The system's Services submenu.
    Services,
    Separator,
}

/// A menu of the menu bar: its title and its entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuModel {
    pub title: String,
    pub entries: Vec<Entry>,
}

pub const EDIT: &str = "Edit";
pub const WINDOW: &str = "Window";
pub const SERVICES: &str = "Services";

fn command(label: impl Into<String>, command: Command) -> Entry {
    Entry::Command {
        label: label.into(),
        command,
    }
}

/// The menu bar of an app shown as `display_name`: the application menu,
/// Edit, so copy and paste reach the focused field, and Window.
#[must_use]
pub fn menu_bar(display_name: &str) -> Vec<MenuModel> {
    vec![
        MenuModel {
            title: display_name.to_owned(),
            entries: vec![
                command(format!("About {display_name}"), Command::About),
                Entry::Separator,
                command("Settings\u{2026}", Command::Settings),
                Entry::Separator,
                Entry::Services,
                Entry::Separator,
                command(format!("Hide {display_name}"), Command::Hide),
                command("Hide Others", Command::HideOthers),
                command("Show All", Command::ShowAll),
                Entry::Separator,
                command(format!("Quit {display_name}"), Command::Quit),
            ],
        },
        MenuModel {
            title: EDIT.to_owned(),
            entries: vec![
                command("Undo", Command::Undo),
                command("Redo", Command::Redo),
                Entry::Separator,
                command("Cut", Command::Cut),
                command("Copy", Command::Copy),
                command("Paste", Command::Paste),
                command("Select All", Command::SelectAll),
            ],
        },
        MenuModel {
            title: WINDOW.to_owned(),
            entries: vec![
                command("Minimize", Command::Minimize),
                command("Zoom", Command::Zoom),
                Entry::Separator,
                command(display_name, Command::ShowMainWindow),
            ],
        },
    ]
}

/// The key the menu bar binds for a command, in the toolkit's notation.
/// `secondary` is Cmd on macOS. Settings keeps the binding the views' keymap
/// gives it, and the edit commands the fields' own bindings.
#[must_use]
pub const fn keys(command: Command) -> Option<&'static str> {
    match command {
        Command::Hide => Some("secondary-h"),
        Command::HideOthers => Some("secondary-alt-h"),
        Command::Quit => Some("secondary-q"),
        Command::Minimize => Some("secondary-m"),
        Command::About
        | Command::Settings
        | Command::ShowAll
        | Command::Zoom
        | Command::ShowMainWindow
        | Command::Undo
        | Command::Redo
        | Command::Cut
        | Command::Copy
        | Command::Paste
        | Command::SelectAll => None,
    }
}
