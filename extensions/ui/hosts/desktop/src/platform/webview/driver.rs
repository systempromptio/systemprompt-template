//! The host loop's side of a web pane: a driver that shows web views and the
//! host that turns the app's requests into driver calls and the driver's
//! events back into reports.

use std::collections::BTreeMap;

use super::pane::{Bounds, Refused, Request, Seen, WebPane};
use super::policy::{self, Scripts};

/// What a web view tells the host loop, tagged with the document it showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaneEvent {
    Loaded {
        pane: u32,
        document: u64,
    },
    Message {
        pane: u32,
        document: u64,
        payload: String,
    },
}

/// Why a driver could not do what it was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriverFault {
    NoView,
    Backend,
}

/// Why a pane request went nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaneFault {
    Refused(Refused),
    Driver(DriverFault),
}

/// A web view backend: one child view per pane, inside one window.
pub trait PaneDriver {
    fn create(&mut self, pane: u32, name: &str, bounds: Bounds) -> Result<(), DriverFault>;
    fn move_to(&mut self, pane: u32, bounds: Bounds) -> Result<(), DriverFault>;
    fn navigate(&mut self, pane: u32, document: u64, html: &str) -> Result<(), DriverFault>;
    fn post(&mut self, pane: u32, message: &str) -> Result<(), DriverFault>;
    fn close(&mut self, pane: u32);
    fn events(&mut self) -> Vec<PaneEvent>;
}

pub fn navigation_allowed(name: &str, url: &str) -> bool {
    let same_document = url
        .split_once('#')
        .is_some_and(|(base, _)| base == "about:blank" || base == "about:srcdoc");
    policy::allows(name, true, url, same_document)
}

pub fn document_html(html: &str, scripts: Scripts) -> String {
    format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">{html}",
        policy::content_security_policy(scripts)
    )
}

/// The web panes of one window and the driver that shows them.
#[derive(Debug)]
pub struct PaneHost<D> {
    driver: D,
    panes: BTreeMap<u32, (WebPane, bool)>,
}

impl<D: PaneDriver> PaneHost<D> {
    pub const fn new(driver: D) -> Self {
        Self {
            driver,
            panes: BTreeMap::new(),
        }
    }

    pub const fn driver(&self) -> &D {
        &self.driver
    }

    pub fn request(&mut self, pane: u32, request: &Request) -> Result<(), PaneFault> {
        let (state, shown) = self
            .panes
            .entry(pane)
            .or_insert_with(|| (WebPane::new(pane), false));
        let frame = state.apply(request).map_err(PaneFault::Refused)?;
        let name = state.frame_name();
        let bounds = state.bounds().unwrap_or(Bounds {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        });
        let created = !*shown && matches!(request, Request::SetBounds(_) | Request::Load { .. });
        if created {
            self.driver
                .create(pane, &name, bounds)
                .map_err(PaneFault::Driver)?;
            *shown = true;
        }
        let done = match request {
            Request::SetBounds(_) if created => Ok(()),
            Request::SetBounds(_) => self.driver.move_to(pane, bounds),
            Request::Load { html, scripts } => {
                let document = frame.map_or(0, |frame| frame.document);
                self.driver
                    .navigate(pane, document, &document_html(html, *scripts))
            },
            Request::Post(message) => self.driver.post(pane, message),
            Request::Dispose => {
                if std::mem::take(shown) {
                    self.driver.close(pane);
                }
                Ok(())
            },
        };
        done.map_err(PaneFault::Driver)
    }

    pub fn poll(&mut self) -> Vec<Seen> {
        self.driver
            .events()
            .into_iter()
            .filter_map(|event| match event {
                PaneEvent::Loaded { pane, document } => self.panes.get(&pane)?.0.ready(document),
                PaneEvent::Message {
                    pane,
                    document,
                    payload,
                } => self.panes.get(&pane)?.0.receive(document, &payload),
            })
            .collect()
    }
}
