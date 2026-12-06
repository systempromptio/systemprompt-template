//! The web pane's contract with the app: plain-data requests the app makes
//! and the reports the pane hands back, with the bookkeeping that keeps each
//! report to the frame and document it came from.

use super::policy::{self, Scripts};
use super::report::{self, Report};

/// A pane's frame: its name (`dynwork-drive-frame:<n>`) and the document it
/// shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub pane: u32,
    pub document: u64,
}

/// A rectangle of the window in logical pixels, where the pane is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What the app asks of a pane.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Load { html: String, scripts: Scripts },
    SetBounds(Bounds),
    Post(String),
    Run(String),
    Dispose,
}

/// What a pane tells the app, tagged with the frame it is about.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    Ready(Frame),
    Report(Frame, Report),
    Frame(Frame, String),
}

/// Why a request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Disposed,
    TooLarge,
    NotLoaded,
}

/// One pane's state: which document is current and whether it is gone.
#[derive(Clone, Copy, Debug)]
pub struct WebPane {
    pane: u32,
    document: u64,
    loaded: bool,
    disposed: bool,
    bounds: Option<Bounds>,
}

impl WebPane {
    pub const fn new(pane: u32) -> Self {
        Self {
            pane,
            document: 0,
            loaded: false,
            disposed: false,
            bounds: None,
        }
    }

    pub fn frame_name(&self) -> String {
        format!("{}:{}", policy::FRAME_NAME, self.pane)
    }

    pub const fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }

    pub fn apply(&mut self, request: &Request) -> Result<Option<Frame>, Refused> {
        if self.disposed {
            return Err(Refused::Disposed);
        }
        match request {
            Request::Load { html, .. } => {
                if !policy::loadable(html) {
                    return Err(Refused::TooLarge);
                }
                self.document += 1;
                self.loaded = true;
                Ok(Some(self.frame()))
            },
            Request::SetBounds(bounds) => {
                self.bounds = Some(Bounds {
                    x: bounds.x,
                    y: bounds.y,
                    width: bounds.width.max(0.0),
                    height: bounds.height.max(0.0),
                });
                Ok(None)
            },
            Request::Post(_) | Request::Run(_) if !self.loaded => Err(Refused::NotLoaded),
            Request::Post(_) | Request::Run(_) => Ok(None),
            Request::Dispose => {
                self.disposed = true;
                Ok(None)
            },
        }
    }

    const fn frame(&self) -> Frame {
        Frame {
            pane: self.pane,
            document: self.document,
        }
    }

    pub fn ready(&self, document: u64) -> Option<Seen> {
        (self.current(document)).then(|| Seen::Ready(self.frame()))
    }

    pub fn receive(&self, document: u64, payload: &str) -> Option<Seen> {
        if !self.current(document) {
            return None;
        }
        report::parse(payload)
            .map(|seen| Seen::Report(self.frame(), seen))
            .or_else(|| {
                report::is_frame_message(payload)
                    .then(|| Seen::Frame(self.frame(), payload.to_owned()))
            })
    }

    const fn current(&self, document: u64) -> bool {
        !self.disposed && self.loaded && document == self.document
    }
}
