//! The frame's sync states: the project with its sync line syncing or failed
//! for each cause the bar and the sidebar's foot name.

use systemprompt_harness::client::screen::governance::{Ago, SyncFailure, SyncLine};

use super::FrameApp;
use super::seed::project;

fn with_sync(line: SyncLine) -> FrameApp {
    let mut app = project();
    app.sync = line;
    app
}

pub fn syncing() -> FrameApp {
    with_sync(SyncLine::Syncing)
}

const fn failed(kind: SyncFailure) -> SyncLine {
    SyncLine::Failed {
        kind,
        ago: Ago::Minutes(2),
    }
}

pub fn sync_failed() -> FrameApp {
    with_sync(failed(SyncFailure::Service))
}

pub fn sync_offline() -> FrameApp {
    with_sync(failed(SyncFailure::Unreachable))
}

pub fn sync_refused() -> FrameApp {
    with_sync(failed(SyncFailure::Refused))
}
