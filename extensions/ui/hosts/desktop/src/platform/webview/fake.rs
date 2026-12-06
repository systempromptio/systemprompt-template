//! A recording pane driver for tests: it keeps every call and hands back the
//! events a test queues.

use super::driver::{DriverFault, PaneDriver, PaneEvent};
use super::pane::Bounds;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DriverCall {
    Create {
        pane: u32,
        name: String,
        bounds: Bounds,
    },
    Move {
        pane: u32,
        bounds: Bounds,
    },
    Navigate {
        pane: u32,
        document: u64,
        html: String,
    },
    Post {
        pane: u32,
        message: String,
    },
    Run {
        pane: u32,
        script: String,
    },
    Close {
        pane: u32,
    },
}

#[derive(Debug, Default)]
pub(crate) struct RecordingDriver {
    pub(crate) calls: Vec<DriverCall>,
    pub(crate) queued: Vec<PaneEvent>,
    pub(crate) failing: bool,
}

impl RecordingDriver {
    fn record(&mut self, call: DriverCall) -> Result<(), DriverFault> {
        if self.failing {
            return Err(DriverFault::Backend);
        }
        self.calls.push(call);
        Ok(())
    }
}

impl PaneDriver for RecordingDriver {
    fn create(&mut self, pane: u32, name: &str, bounds: Bounds) -> Result<(), DriverFault> {
        self.record(DriverCall::Create {
            pane,
            name: name.to_owned(),
            bounds,
        })
    }

    fn move_to(&mut self, pane: u32, bounds: Bounds) -> Result<(), DriverFault> {
        self.record(DriverCall::Move { pane, bounds })
    }

    fn navigate(&mut self, pane: u32, document: u64, html: &str) -> Result<(), DriverFault> {
        self.record(DriverCall::Navigate {
            pane,
            document,
            html: html.to_owned(),
        })
    }

    fn post(&mut self, pane: u32, message: &str) -> Result<(), DriverFault> {
        self.record(DriverCall::Post {
            pane,
            message: message.to_owned(),
        })
    }

    fn run(&mut self, pane: u32, script: &str) -> Result<(), DriverFault> {
        self.record(DriverCall::Run {
            pane,
            script: script.to_owned(),
        })
    }

    fn close(&mut self, pane: u32) {
        self.calls.push(DriverCall::Close { pane });
    }

    fn events(&mut self) -> Vec<PaneEvent> {
        std::mem::take(&mut self.queued)
    }
}
