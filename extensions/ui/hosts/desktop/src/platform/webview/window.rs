//! The window's web panes.
//!
//! One pane host per native window, kept on the UI
//! thread that owns the window, made when Rune makes the native window (and
//! again when it makes it anew) and reached by the live frame each poll.

use std::cell::RefCell;

use super::driver::{DriverFault, PaneDriver, PaneEvent, PaneHost};
use super::pane::Bounds;

/// The panes of the open window, over whichever driver shows them.
pub type WindowPanes = PaneHost<Box<dyn PaneDriver>>;

thread_local! {
    static PANES: RefCell<Option<WindowPanes>> = const { RefCell::new(None) };
}

pub fn install(driver: Box<dyn PaneDriver>) {
    PANES.with(|panes| *panes.borrow_mut() = Some(PaneHost::new(driver)));
}

pub fn release() {
    PANES.with(|panes| drop(panes.borrow_mut().take()));
}

// Why: a window without panes (a build without web views, a headless run,
// a test) answers None and the slot stays as it is.
pub fn with_panes<R>(f: impl FnOnce(&mut WindowPanes) -> R) -> Option<R> {
    PANES.with(|panes| panes.borrow_mut().as_mut().map(f))
}

// Why: Rune polls only when woken, so each pane event wakes the window.
#[cfg(feature = "webview")]
pub fn attach(window: &rune::WindowHandle, wake: impl Fn() + 'static) {
    let panes = super::wry_driver::WryPanes::new(window.clone(), std::rc::Rc::new(wake));
    install(Box::new(panes));
}

#[cfg(not(feature = "webview"))]
pub fn attach(_: &rune::WindowHandle, wake: impl Fn() + 'static) {
    drop(wake);
}

impl PaneDriver for Box<dyn PaneDriver> {
    fn create(&mut self, pane: u32, name: &str, bounds: Bounds) -> Result<(), DriverFault> {
        (**self).create(pane, name, bounds)
    }

    fn move_to(&mut self, pane: u32, bounds: Bounds) -> Result<(), DriverFault> {
        (**self).move_to(pane, bounds)
    }

    fn navigate(&mut self, pane: u32, document: u64, html: &str) -> Result<(), DriverFault> {
        (**self).navigate(pane, document, html)
    }

    fn post(&mut self, pane: u32, message: &str) -> Result<(), DriverFault> {
        (**self).post(pane, message)
    }

    fn run(&mut self, pane: u32, script: &str) -> Result<(), DriverFault> {
        (**self).run(pane, script)
    }

    fn close(&mut self, pane: u32) {
        (**self).close(pane);
    }

    fn events(&mut self) -> Vec<PaneEvent> {
        (**self).events()
    }
}
