//! The pane driver over wry: each pane a child web view of the host window,
//! every navigation put to the frame policy.

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use wry::dpi::{LogicalPosition, LogicalSize};
use wry::raw_window_handle::HasWindowHandle;
use wry::{PageLoadEvent, Rect, WebView, WebViewBuilder};

use super::observer::observer;

use super::driver::{DriverFault, PaneDriver, PaneEvent, navigation_allowed};
use super::pane::Bounds;

fn backend<E>(error: E) -> DriverFault {
    drop(error);
    DriverFault::Backend
}

fn rect(bounds: Bounds) -> Rect {
    Rect {
        position: LogicalPosition::new(bounds.x, bounds.y).into(),
        size: LogicalSize::new(bounds.width, bounds.height).into(),
    }
}

struct ChildView {
    view: WebView,
    document: Arc<AtomicU64>,
}

// Why: Rune lends its native window's handle only inside a callback, so a
// child view is built there; a parent is any window that lends one so.
pub trait Parent {
    fn child(
        &self,
        build: Box<dyn FnOnce(&dyn HasWindowHandle) -> wry::Result<WebView> + '_>,
    ) -> Result<WebView, DriverFault>;
}

impl Parent for rune::WindowHandle {
    fn child(
        &self,
        build: Box<dyn FnOnce(&dyn HasWindowHandle) -> wry::Result<WebView> + '_>,
    ) -> Result<WebView, DriverFault> {
        self.with_raw_handle(|handle| build(&handle))
            .map_err(backend)?
            .map_err(backend)
    }
}

/// The wry driver: the panes of one window, their events on a channel.
pub struct WryPanes<W> {
    window: W,
    wake: Rc<dyn Fn()>,
    views: BTreeMap<u32, ChildView>,
    sender: Sender<PaneEvent>,
    inbox: Receiver<PaneEvent>,
}

impl<W> std::fmt::Debug for WryPanes<W> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("WryPanes")
            .field("panes", &self.views.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl<W: Parent> WryPanes<W> {
    pub fn new(window: W, wake: Rc<dyn Fn()>) -> Self {
        let (sender, inbox) = channel();
        Self {
            window,
            wake,
            views: BTreeMap::new(),
            sender,
            inbox,
        }
    }

    fn view(&self, pane: u32) -> Result<&ChildView, DriverFault> {
        self.views.get(&pane).ok_or(DriverFault::NoView)
    }
}

impl<W: Parent> PaneDriver for WryPanes<W> {
    fn create(&mut self, pane: u32, name: &str, bounds: Bounds) -> Result<(), DriverFault> {
        let document = Arc::new(AtomicU64::new(0));
        let frame = name.to_owned();
        let (loads, messages) = (self.sender.clone(), self.sender.clone());
        let (loaded, sent) = (Arc::clone(&document), Arc::clone(&document));
        let script = observer();
        let (woken, waking) = (Rc::clone(&self.wake), Rc::clone(&self.wake));
        let view = self
            .window
            .child(Box::new(move |parent: &dyn HasWindowHandle| {
                WebViewBuilder::new()
                    .with_bounds(rect(bounds))
                    .with_initialization_script(&script)
                    .with_navigation_handler(move |url| navigation_allowed(&frame, &url))
                    .with_on_page_load_handler(move |event, _| {
                        if matches!(event, PageLoadEvent::Finished) {
                            // Why: discard-ok: a closed host has dropped the receiver.
                            drop(loads.send(PaneEvent::Loaded {
                                pane,
                                document: loaded.load(Ordering::Acquire),
                            }));
                            woken();
                        }
                    })
                    .with_ipc_handler(move |request| {
                        // Why: discard-ok: a closed host has dropped the receiver.
                        drop(messages.send(PaneEvent::Message {
                            pane,
                            document: sent.load(Ordering::Acquire),
                            payload: request.into_body(),
                        }));
                        waking();
                    })
                    .build_as_child(&parent)
            }))?;
        self.views.insert(pane, ChildView { view, document });
        Ok(())
    }

    fn move_to(&mut self, pane: u32, bounds: Bounds) -> Result<(), DriverFault> {
        self.view(pane)?
            .view
            .set_bounds(rect(bounds))
            .map_err(backend)
    }

    fn navigate(&mut self, pane: u32, document: u64, html: &str) -> Result<(), DriverFault> {
        let child = self.view(pane)?;
        child.document.store(document, Ordering::Release);
        child.view.load_html(html).map_err(backend)
    }

    fn post(&mut self, pane: u32, message: &str) -> Result<(), DriverFault> {
        let data = serde_json::to_string(message).map_err(backend)?;
        self.view(pane)?
            .view
            .evaluate_script(&format!(
                "window.dispatchEvent(new MessageEvent('message', {{ data: {data} }}))"
            ))
            .map_err(backend)
    }

    fn run(&mut self, pane: u32, script: &str) -> Result<(), DriverFault> {
        self.view(pane)?
            .view
            .evaluate_script(script)
            .map_err(backend)
    }

    fn close(&mut self, pane: u32) {
        self.views.remove(&pane);
    }

    fn events(&mut self) -> Vec<PaneEvent> {
        self.inbox.try_iter().collect()
    }
}
