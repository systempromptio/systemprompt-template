//! The tray icon (Windows notification area, Linux StatusNotifierItem) and
//! the menu-bar item (macOS `NSStatusItem`): Show, New session and Quit.
//! A primary click shows the window. Rune runs the Windows and Linux tray on
//! a thread of its own and the macOS one on the main thread; either way the
//! handler only forwards to the app through its `AppHandle`, which wakes the
//! event loop.
//!
//! Linux shows the icon where a tray host runs (KDE, most bars; GNOME needs
//! the AppIndicator extension). Without one the tray is still made and the
//! icon appears once a host starts.

use systemprompt_ui_views::components::theme::rune::{
    AppHandle, TrayError, TrayEvent, TrayItem, TraySpec, Tx,
};

use super::{Identity, icon};

pub use systemprompt_ui_views::components::theme::rune::Tray;

const SHOW: &str = "show";
const NEW_SESSION: &str = "new-session";
const QUIT: &str = "quit";

/// The words the menu shows. The views' strings table owns user-facing copy;
/// these three stay here because the tray is drawn by the system, not a view.
const SHOW_LABEL: &str = "Show";
const NEW_SESSION_LABEL: &str = "New session";
const QUIT_LABEL: &str = "Quit";

fn menu(identity: &Identity) -> Vec<TrayItem> {
    vec![
        TrayItem::action(SHOW, format!("{SHOW_LABEL} {}", identity.display_name())),
        TrayItem::action(NEW_SESSION, NEW_SESSION_LABEL),
        TrayItem::Separator,
        TrayItem::action(QUIT, format!("{QUIT_LABEL} {}", identity.display_name())),
    ]
}

pub(super) fn install<S: 'static>(
    identity: &'static Identity,
    handle: AppHandle<S>,
    new_session: fn(&mut S, &mut Tx),
) -> Option<Tray> {
    let icon = icon::tray_icon()?;
    let spec = TraySpec::new(identity.app_id(), identity.display_name(), icon)
        .tooltip(identity.display_name())
        .icon_name(identity.app_id())
        .menu(menu(identity));
    let made = Tray::new(spec, move |event| on_event(&handle, new_session, event));
    match made {
        Ok(tray) => Some(tray),
        Err(TrayError::Unsupported) => {
            tracing::warn!("this system has no tray; the app is reached from its window only");
            None
        },
        Err(error) => {
            tracing::error!(%error, "the tray icon was not made");
            None
        },
    }
}

fn on_event<S: 'static>(handle: &AppHandle<S>, new_session: fn(&mut S, &mut Tx), event: TrayEvent) {
    match event {
        TrayEvent::Activate { token: Some(token) } => handle.activate(token),
        TrayEvent::Activate { token: None } => handle.open(),
        TrayEvent::Menu(id) => match id.as_str() {
            SHOW => handle.open(),
            NEW_SESSION => {
                handle.open();
                handle.update(move |state, tx| new_session(state, tx));
            },
            QUIT => handle.quit(),
            other => tracing::debug!(item = other, "a tray item the host does not know"),
        },
        other => tracing::debug!(?other, "a tray event the host does not handle"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_offers_show_new_session_and_quit() {
        let ids: Vec<String> = menu(systemprompt_harness_brand::identity())
            .into_iter()
            .filter_map(|item| match item {
                TrayItem::Action { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(ids, [SHOW, NEW_SESSION, QUIT]);
    }
}
