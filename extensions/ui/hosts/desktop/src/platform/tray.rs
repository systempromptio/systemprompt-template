//! The tray icon (Windows notification area, Linux `StatusNotifierItem`) and
//! the menu-bar item (macOS `NSStatusItem`): Show, New session and Quit,
//! under a line saying what is under way (sessions running, a session
//! waiting on approval, unread notifications), which the tooltip carries
//! too. The window reports that state with [`show`] as it draws; the tray
//! is only touched when it changes.
//! A primary click shows the window. Rune runs the Windows and Linux tray on
//! a thread of its own and the macOS one on the main thread; either way the
//! handler only forwards to the app through its `AppHandle`, which wakes the
//! event loop.
//!
//! Linux shows the icon where a tray host runs (KDE, most bars; GNOME needs
//! the `AppIndicator` extension). Without one the tray is still made and the
//! icon appears once a host starts.

use std::cell::RefCell;

use systemprompt_ui_views::components::theme::rune::{
    App, AppHandle, TrayError, TrayEvent, TrayItem, TraySpec, Tx,
};

use super::{Identity, icon};

pub use systemprompt_ui_views::components::theme::rune::Tray;

const STATUS: &str = "status";
const SHOW: &str = "show";
const NEW_SESSION: &str = "new-session";
const QUIT: &str = "quit";

// Why: The words the menu shows. The views' strings table owns user-facing
// copy; these three stay here because the tray is drawn by the system, not a
// view.
const SHOW_LABEL: &str = "Show";
const NEW_SESSION_LABEL: &str = "New session";
const QUIT_LABEL: &str = "Quit";

/// What the tray says is under way: the sessions running, whether one waits
/// on the person's approval, and the notifications unread.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrayStatus {
    pub running: usize,
    pub awaiting_approval: bool,
    pub unread: u64,
}

struct Installed {
    tray: Tray,
    identity: &'static Identity,
    status: TrayStatus,
}

thread_local! {
    static INSTALLED: RefCell<Option<Installed>> = const { RefCell::new(None) };
}

/// Keeps the tray alive; dropping it takes the tray down.
#[derive(Debug)]
pub struct TrayGuard(());

impl Drop for TrayGuard {
    fn drop(&mut self) {
        INSTALLED.with(|installed| {
            if let Ok(mut installed) = installed.try_borrow_mut() {
                drop(installed.take());
            }
        });
    }
}

fn counted(n: u64, one: &str, many: &str) -> Option<String> {
    match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {many}")),
    }
}

fn status_line(status: TrayStatus) -> Option<String> {
    let running = u64::try_from(status.running).unwrap_or(u64::MAX);
    let parts: Vec<String> = [
        counted(running, "session running", "sessions running"),
        status
            .awaiting_approval
            .then(|| "waiting on your approval".to_owned()),
        counted(status.unread, "unread notification", "unread notifications"),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn tooltip(identity: &Identity, status: TrayStatus) -> String {
    status_line(status).map_or_else(
        || identity.display_name().to_owned(),
        |line| format!("{}: {line}", identity.display_name()),
    )
}

fn menu(identity: &Identity, status: TrayStatus) -> Vec<TrayItem> {
    let mut items = Vec::new();
    if let Some(line) = status_line(status) {
        items.push(TrayItem::action(STATUS, line).enabled(false));
        items.push(TrayItem::Separator);
    }
    items.extend([
        TrayItem::action(SHOW, format!("{SHOW_LABEL} {}", identity.display_name())),
        TrayItem::action(NEW_SESSION, NEW_SESSION_LABEL),
        TrayItem::Separator,
        TrayItem::action(QUIT, format!("{QUIT_LABEL} {}", identity.display_name())),
    ]);
    items
}

// Why: called as the window draws, so it compares first and touches the
// system tray only when what it says has changed.
pub fn show(status: TrayStatus) {
    INSTALLED.with(|installed| {
        let Ok(mut installed) = installed.try_borrow_mut() else {
            return;
        };
        let Some(live) = installed.as_mut().filter(|live| live.status != status) else {
            return;
        };
        live.status = status;
        live.tray.set_tooltip(tooltip(live.identity, status));
        live.tray.set_menu(menu(live.identity, status));
    });
}

// Why: AppKit makes a status item only once NSApplication holds its window
// server connection, which Rune opens as the run starts; made earlier, macOS
// aborts in CGSConnectionByID. So the item is made at the first ready window,
// once, and the guard returned here takes it down after the run.
pub(super) fn install<S: 'static>(
    app: App<S>,
    identity: &'static Identity,
    new_session: fn(&mut S, &mut Tx),
) -> (App<S>, TrayGuard) {
    let handle = app.handle();
    let app = app.on_ready(move |_| {
        let made = INSTALLED.with(|installed| installed.try_borrow().is_ok_and(|i| i.is_some()));
        if !made {
            make(identity, handle.clone(), new_session);
        }
    });
    (app, TrayGuard(()))
}

fn make<S: 'static>(
    identity: &'static Identity,
    handle: AppHandle<S>,
    new_session: fn(&mut S, &mut Tx),
) -> bool {
    let Some(icon) = icon::tray_icon() else {
        return false;
    };
    let status = TrayStatus::default();
    let spec = TraySpec::new(identity.app_id(), identity.display_name(), icon)
        .tooltip(tooltip(identity, status))
        .icon_name(identity.app_id())
        .menu(menu(identity, status));
    let made = Tray::new(spec, move |event| on_event(&handle, new_session, event));
    match made {
        Ok(tray) => {
            INSTALLED.with(|installed| {
                if let Ok(mut installed) = installed.try_borrow_mut() {
                    *installed = Some(Installed {
                        tray,
                        identity,
                        status,
                    });
                }
            });
            true
        },
        Err(TrayError::Unsupported) => {
            tracing::warn!("this system has no tray; the app is reached from its window only");
            false
        },
        Err(error) => {
            tracing::error!(%error, "the tray icon was not made");
            false
        },
    }
}

fn on_event<S: 'static>(handle: &AppHandle<S>, new_session: fn(&mut S, &mut Tx), event: TrayEvent) {
    match event {
        TrayEvent::Activate { token: Some(token) } => handle.activate(token),
        TrayEvent::Activate { token: None } => handle.open(),
        TrayEvent::Menu(id) => match id.as_str() {
            SHOW | STATUS => handle.open(),
            NEW_SESSION => {
                handle.open();
                handle.update(new_session);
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
        let ids: Vec<String> = menu(
            systemprompt_harness_brand::identity(),
            TrayStatus::default(),
        )
        .into_iter()
        .filter_map(|item| match item {
            TrayItem::Action { id, .. } => Some(id),
            _ => None,
        })
        .collect();
        assert_eq!(ids, [SHOW, NEW_SESSION, QUIT]);
    }

    #[test]
    fn the_tooltip_and_the_menu_say_what_is_under_way() {
        let identity = systemprompt_harness_brand::identity();
        let status = TrayStatus {
            running: 2,
            awaiting_approval: true,
            unread: 1,
        };
        let line = "2 sessions running, waiting on your approval, 1 unread notification";
        assert_eq!(
            tooltip(identity, status),
            format!("{}: {line}", identity.display_name())
        );
        assert_eq!(
            menu(identity, status).first(),
            Some(&TrayItem::action(STATUS, line).enabled(false))
        );
        assert_eq!(
            tooltip(identity, TrayStatus::default()),
            identity.display_name()
        );
    }
}
