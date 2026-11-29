//! The application menu model: its menus in order, the standard entries of
//! each, and the keys the menu bar binds.

use systemprompt_harness_shell::app::menu::{self, Command, Entry, MenuModel};

const NAME: &str = "systemprompt Harness Canary";

fn commands(menu: &MenuModel) -> Vec<Command> {
    menu.entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Command { command, .. } => Some(*command),
            Entry::Services | Entry::Separator => None,
        })
        .collect()
}

fn label(menu: &MenuModel, wanted: Command) -> Option<&str> {
    menu.entries.iter().find_map(|entry| match entry {
        Entry::Command { label, command } if *command == wanted => Some(label.as_str()),
        Entry::Command { .. } | Entry::Services | Entry::Separator => None,
    })
}

#[test]
fn the_bar_is_the_application_menu_then_edit_then_window() {
    let titles: Vec<String> = menu::menu_bar(NAME)
        .into_iter()
        .map(|menu| menu.title)
        .collect();
    assert_eq!(titles, [NAME, menu::EDIT, menu::WINDOW]);
}

#[test]
fn the_application_menu_names_the_app_and_ends_with_quit() {
    let bar = menu::menu_bar(NAME);
    let app = &bar[0];
    assert_eq!(
        commands(app),
        [
            Command::About,
            Command::Settings,
            Command::Hide,
            Command::HideOthers,
            Command::ShowAll,
            Command::Quit,
        ]
    );
    assert_eq!(
        label(app, Command::About),
        Some("About systemprompt Harness Canary")
    );
    assert_eq!(
        label(app, Command::Hide),
        Some("Hide systemprompt Harness Canary")
    );
    assert_eq!(
        label(app, Command::Quit),
        Some("Quit systemprompt Harness Canary")
    );
    assert!(app.entries.contains(&Entry::Services));
    assert_eq!(
        app.entries.last(),
        label(app, Command::Quit)
            .map(|quit| Entry::Command {
                label: quit.to_owned(),
                command: Command::Quit,
            })
            .as_ref()
    );
}

#[test]
fn the_edit_menu_carries_every_field_command() {
    let bar = menu::menu_bar(NAME);
    assert_eq!(
        commands(&bar[1]),
        [
            Command::Undo,
            Command::Redo,
            Command::Cut,
            Command::Copy,
            Command::Paste,
            Command::SelectAll,
        ]
    );
}

#[test]
fn the_window_menu_minimizes_zooms_and_brings_back_the_main_window() {
    let bar = menu::menu_bar(NAME);
    let window = &bar[2];
    assert_eq!(
        commands(window),
        [Command::Minimize, Command::Zoom, Command::ShowMainWindow]
    );
    assert_eq!(label(window, Command::ShowMainWindow), Some(NAME));
}

#[test]
fn no_menu_starts_ends_or_doubles_a_separator() {
    for menu in menu::menu_bar(NAME) {
        assert_ne!(
            menu.entries.first(),
            Some(&Entry::Separator),
            "{}",
            menu.title
        );
        assert_ne!(
            menu.entries.last(),
            Some(&Entry::Separator),
            "{}",
            menu.title
        );
        assert!(
            !menu
                .entries
                .windows(2)
                .any(|pair| pair[0] == Entry::Separator && pair[1] == Entry::Separator),
            "{}",
            menu.title
        );
    }
}

#[test]
fn the_bar_binds_the_standard_keys_and_leaves_the_rest_to_their_owners() {
    assert_eq!(menu::keys(Command::Quit), Some("secondary-q"));
    assert_eq!(menu::keys(Command::Hide), Some("secondary-h"));
    assert_eq!(menu::keys(Command::HideOthers), Some("secondary-alt-h"));
    assert_eq!(menu::keys(Command::Minimize), Some("secondary-m"));
    for owned in [
        Command::Settings,
        Command::Copy,
        Command::Paste,
        Command::Undo,
    ] {
        assert_eq!(menu::keys(owned), None, "{owned:?}");
    }
}
