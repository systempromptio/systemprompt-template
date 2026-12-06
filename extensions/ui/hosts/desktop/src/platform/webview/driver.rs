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
    fn run(&mut self, pane: u32, script: &str) -> Result<(), DriverFault>;
    fn close(&mut self, pane: u32);
    fn events(&mut self) -> Vec<PaneEvent>;
}

pub fn navigation_allowed(name: &str, url: &str) -> bool {
    let same_document = url
        .split_once('#')
        .is_some_and(|(base, _)| base == "about:blank" || base == "about:srcdoc");
    policy::allows(name, true, url, same_document)
}

// Why: the policy goes after a leading doctype, since a tag before the
// doctype makes it a parse error and puts the page in quirks mode.
pub fn document_html(html: &str, scripts: Scripts) -> String {
    let meta = format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{}\">",
        policy::content_security_policy(scripts)
    );
    let lead = html.len() - html.trim_start().len();
    let doctype_end = html
        .get(lead..lead + DOCTYPE.len())
        .filter(|head| head.eq_ignore_ascii_case(DOCTYPE))
        .and_then(|_| html.get(lead..)?.find('>'))
        .map(|close| lead + close + 1);
    match doctype_end.and_then(|end| html.split_at_checked(end)) {
        Some((head, rest)) => format!("{head}{meta}{rest}"),
        None => format!("{meta}{html}"),
    }
}

const DOCTYPE: &str = "<!doctype";

/// The web panes of one window and the driver that shows them.
#[derive(Debug)]
pub struct PaneHost<D> {
    driver: D,
    panes: BTreeMap<u32, (WebPane, bool)>,
    // Why: a slot numbers its panes upwards and never reuses one, so a
    // disposed pane is dropped from `panes` and any number at or below the
    // highest disposed one that is not held is refused as disposed.
    retired: Option<u32>,
}

impl<D: PaneDriver> PaneHost<D> {
    pub const fn new(driver: D) -> Self {
        Self {
            driver,
            panes: BTreeMap::new(),
            retired: None,
        }
    }

    pub const fn driver(&self) -> &D {
        &self.driver
    }

    pub fn request(&mut self, pane: u32, request: &Request) -> Result<(), PaneFault> {
        if self.retired.is_some_and(|last| pane <= last) && !self.panes.contains_key(&pane) {
            return Err(PaneFault::Refused(Refused::Disposed));
        }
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
            Request::Run(script) => self.driver.run(pane, script),
            Request::Dispose => {
                if std::mem::take(shown) {
                    self.driver.close(pane);
                }
                self.panes.remove(&pane);
                self.retired = self.retired.max(Some(pane));
                Ok(())
            },
        };
        done.map_err(PaneFault::Driver)
    }

    #[cfg(test)]
    pub(crate) const fn driver_mut(&mut self) -> &mut D {
        &mut self.driver
    }

    #[cfg(test)]
    pub(super) fn held(&self) -> usize {
        self.panes.len()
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
