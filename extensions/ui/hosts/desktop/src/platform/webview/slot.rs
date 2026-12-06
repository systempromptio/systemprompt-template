//! The live page's frame slot: one pane loaded per document, moved with the
//! slot's rectangle on each layout and closed with the page; without the
//! `webview` feature it stays unavailable.

use super::driver::{PaneDriver, PaneFault, PaneHost};
use super::pane::{Bounds, Request};
use super::policy::Scripts;

pub const AVAILABLE: bool = cfg!(feature = "webview");

// Why: a slot that moved less than half a logical pixel keeps its pane where
// it is, so a layout that only rounds differently sends nothing.
const STILL: f64 = 0.5;

/// What the slot shows now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotView {
    Unavailable,
    Pending,
    Shown(u32),
    Failed,
}

/// One window's live-page pane: the document it shows and where.
#[derive(Clone, Debug)]
pub struct LiveSlot {
    pane: u32,
    document: Option<String>,
    bounds: Option<Bounds>,
    fault: Option<PaneFault>,
    available: bool,
}

#[must_use]
pub fn bounds_of(rect: [f32; 4]) -> Bounds {
    Bounds {
        x: f64::from(rect[0]),
        y: f64::from(rect[1]),
        width: f64::from(rect[2]),
        height: f64::from(rect[3]),
    }
}

impl Default for LiveSlot {
    fn default() -> Self {
        Self::new(AVAILABLE)
    }
}

fn moved(from: Option<Bounds>, to: Bounds) -> bool {
    from.is_none_or(|b| {
        (b.x - to.x).abs() >= STILL
            || (b.y - to.y).abs() >= STILL
            || (b.width - to.width).abs() >= STILL
            || (b.height - to.height).abs() >= STILL
    })
}

impl LiveSlot {
    #[must_use]
    pub const fn new(available: bool) -> Self {
        Self {
            pane: 1,
            document: None,
            bounds: None,
            fault: None,
            available,
        }
    }

    #[must_use]
    pub const fn view(&self) -> SlotView {
        if !self.available {
            return SlotView::Unavailable;
        }
        if self.fault.is_some() {
            SlotView::Failed
        } else if self.document.is_some() {
            SlotView::Shown(self.pane)
        } else {
            SlotView::Pending
        }
    }

    #[must_use]
    pub const fn fault(&self) -> Option<PaneFault> {
        self.fault
    }

    fn send<D: PaneDriver>(&mut self, host: &mut PaneHost<D>, request: &Request) {
        if let Err(fault) = host.request(self.pane, request) {
            self.fault = Some(fault);
        }
    }

    pub fn open<D: PaneDriver>(
        &mut self,
        host: &mut PaneHost<D>,
        (document, html, scripts): (&str, &str, Scripts),
    ) {
        if !self.available || self.document.as_deref() == Some(document) {
            return;
        }
        if self.document.is_some() {
            self.close(host);
        }
        self.document = Some(document.to_owned());
        self.fault = None;
        let load = Request::Load {
            html: html.to_owned(),
            scripts,
        };
        self.send(host, &load);
        if let Some(bounds) = self.bounds {
            self.send(host, &Request::SetBounds(bounds));
        }
    }

    pub fn layout<D: PaneDriver>(&mut self, host: &mut PaneHost<D>, rect: [f32; 4]) {
        let bounds = bounds_of(rect);
        if !self.available || !moved(self.bounds, bounds) {
            return;
        }
        self.bounds = Some(bounds);
        if self.document.is_some() {
            self.send(host, &Request::SetBounds(bounds));
        }
    }

    #[must_use]
    pub fn document(&self) -> Option<&str> {
        self.document.as_deref()
    }

    pub fn post<D: PaneDriver>(&mut self, host: &mut PaneHost<D>, message: &str) {
        if self.document.is_some() {
            self.send(host, &Request::Post(message.to_owned()));
        }
    }

    pub fn run<D: PaneDriver>(&mut self, host: &mut PaneHost<D>, script: &str) {
        if self.document.is_some() {
            self.send(host, &Request::Run(script.to_owned()));
        }
    }

    // Why: a disposed pane is never reused, so the next document gets the next
    // number.
    pub fn close<D: PaneDriver>(&mut self, host: &mut PaneHost<D>) {
        if self.document.take().is_none() {
            return;
        }
        self.send(host, &Request::Dispose);
        self.pane = self.pane.wrapping_add(1).max(1);
        self.bounds = None;
    }
}
