//! The application menu installed in the toolkit: the commands the app
//! handles itself (About, Hide, Quit, the window commands), the keys bound to
//! them, and the menus built from [`menu::menu_bar`].
//!
//! The edit commands are the text fields' own actions, so the menu reaches the
//! focused field; Settings is the frame's command.

use gpui_kit::base::input as edit;
use gpui_kit::{Action, App, KeyBinding, Menu, MenuItem, OsAction, PromptLevel, SystemMenuType};
use systemprompt_harness_brand::Identity;
use systemprompt_harness_views::keymap::OpenSettings;

use crate::app::menu::{self, Command, Entry, MenuModel};
use crate::app::platform;
use crate::app::window::MainWindow;

gpui_kit::actions!(
    harness_shell,
    [
        About,
        Quit,
        Hide,
        HideOthers,
        ShowAll,
        Minimize,
        Zoom,
        ShowMainWindow
    ]
);

const ABOUT_BUTTON: &str = "OK";

pub(crate) fn install(identity: &'static Identity, cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx| {
        with_active_window(cx, gpui_kit::Window::minimize_window);
    });
    cx.on_action(|_: &Zoom, cx| with_active_window(cx, gpui_kit::Window::zoom_window));
    cx.on_action(|_: &ShowMainWindow, cx| {
        MainWindow::show(cx);
    });
    cx.on_action(move |_: &About, cx| about(identity, cx));

    let model = menu::menu_bar(identity.display_name());
    if platform::BINDS_MENU_KEYS {
        bind_keys(&model, cx);
    }
    cx.set_menus(model.into_iter().map(to_menu));
}

fn with_active_window(cx: &mut App, apply: fn(&gpui_kit::Window)) {
    if let Some(handle) = cx.active_window()
        && handle.update(cx, |_, window, _| apply(window)).is_err()
    {
        tracing::debug!("the active window closed before the menu command reached it");
    }
}

fn about(identity: &'static Identity, cx: &mut App) {
    let Some(handle) = MainWindow::show(cx) else {
        return;
    };
    let detail = format!("Version {}", identity.version());
    let shown = handle.update(cx, |_, window, cx| {
        // Why: discard-ok: the box has one button and nothing follows it.
        let _answer = window.prompt(
            PromptLevel::Info,
            identity.display_name(),
            Some(&detail),
            &[ABOUT_BUTTON],
            cx,
        );
    });
    if shown.is_err() {
        tracing::debug!("the main window closed before the About box opened");
    }
}

fn action(command: Command) -> (Box<dyn Action>, Option<OsAction>) {
    match command {
        Command::About => (Box::new(About), None),
        Command::Settings => (Box::new(OpenSettings), None),
        Command::Hide => (Box::new(Hide), None),
        Command::HideOthers => (Box::new(HideOthers), None),
        Command::ShowAll => (Box::new(ShowAll), None),
        Command::Quit => (Box::new(Quit), None),
        Command::Undo => (Box::new(edit::Undo), Some(OsAction::Undo)),
        Command::Redo => (Box::new(edit::Redo), Some(OsAction::Redo)),
        Command::Cut => (Box::new(edit::Cut), Some(OsAction::Cut)),
        Command::Copy => (Box::new(edit::Copy), Some(OsAction::Copy)),
        Command::Paste => (Box::new(edit::Paste), Some(OsAction::Paste)),
        Command::SelectAll => (Box::new(edit::SelectAll), Some(OsAction::SelectAll)),
        Command::Minimize => (Box::new(Minimize), None),
        Command::Zoom => (Box::new(Zoom), None),
        Command::ShowMainWindow => (Box::new(ShowMainWindow), None),
    }
}

fn to_menu(model: MenuModel) -> Menu {
    Menu::new(model.title).items(model.entries.into_iter().map(to_item))
}

fn to_item(entry: Entry) -> MenuItem {
    match entry {
        Entry::Separator => MenuItem::separator(),
        Entry::Services => MenuItem::os_submenu(menu::SERVICES, SystemMenuType::Services),
        Entry::Command { label, command } => {
            let (action, os_action) = action(command);
            MenuItem::Action {
                name: label.into(),
                action,
                os_action,
                checked: false,
                disabled: false,
            }
        },
    }
}

// Why: the toolkit resolves the `secondary` modifier only in
// `KeyBinding::load`. A binding that does not parse leaves its command in the
// menu without a key, so it is reported and skipped.
fn bind_keys(model: &[MenuModel], cx: &mut App) {
    let bindings: Vec<KeyBinding> = model
        .iter()
        .flat_map(|menu| &menu.entries)
        .filter_map(|entry| match entry {
            Entry::Command { command, .. } => Some(*command),
            Entry::Services | Entry::Separator => None,
        })
        .filter_map(|command| {
            let keys = menu::keys(command)?;
            KeyBinding::load(keys, action(command).0, None, false, None, cx)
                .inspect_err(|error| tracing::error!(keys, error = %error, "key binding rejected"))
                .ok()
        })
        .collect();
    cx.bind_keys(bindings);
}
