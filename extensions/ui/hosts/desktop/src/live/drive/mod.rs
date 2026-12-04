//! The driven copy: with `--drive <dir>` the live window tells a test driver
//! where its named parts are and takes typed keys from it,
//!
//! so a script can walk the real window with no person in it
//! (`scripts/harness/walk`).
//!
//! The window writes `<dir>/state.json` whenever what it says changes: the
//! rectangle, in window points, of each part the walk presses or waits for,
//! and a few facts of the app's state (a run going, the gate up, the open
//! destination and Settings section, the overlays, the calls in the dock). It
//! reads `<dir>/commands.jsonl` as the driver appends to it: `{"text": "..."}`
//! types into the focused field and `{"key": "Enter"}` presses a named key, and
//! `{"chord": "Mod+K"}` a key with its modifiers, all through Rune's own key
//! routing; `{"reveal": "KEY"}` scrolls a part into view and `{"page": "KEY"}`
//! a list by a page, a part reported under an alias found by its real key.
//! Presses of the pointer are the driver's: it posts them to this window as the
//! system would. Nothing here runs without the flag.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use systemprompt_ui_views::components::theme::rune::{AppHandle, Cx};

use super::LiveApp;
use crate::owned_thread::{OwnedThread, StopSignal};

// Why: the Drive destination's actions sit here, apart from the driven copy.
pub mod actions;
mod command;
// Why: the open text document edited in place over the collab routes.
pub mod edit;
// Why: the browser, workspace, share panel and tabs joined to the window.
mod part_list;
mod parts;
pub(crate) mod port;
mod row_keys;
// Why: a workbook and a deck opened live, joined to the sheet and deck views.
pub mod sheet;
pub mod slides;
pub mod ui;

pub use command::keys_of;
use command::{Scroll, scroll_of};
pub(super) use row_keys::part_key;
#[cfg(test)]
pub(super) use row_keys::row_keys;

#[derive(Debug, thiserror::Error)]
pub enum DriveError {
    #[error("--drive {}: {source}", path.display())]
    Path {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("the driven copy was started twice")]
    StartedTwice,
    #[error("the drive thread did not start: {0}")]
    Thread(#[source] std::io::Error),
}

const STATE_FILE: &str = "state.json";
const COMMANDS_FILE: &str = "commands.jsonl";
const POLL: Duration = Duration::from_millis(40);

struct Drive {
    state: PathBuf,
    last: Mutex<String>,
    // Why: a state the window could not write (the driver held the file
    // open as it read it) is written again by the follower thread; the
    // view may not run again until something else changes, and a row
    // drawn last would otherwise never be reported.
    pending: Mutex<Option<String>>,
}

// Why: the driver never reads half a file: the state is written beside its
// place and moved over it.
fn put(drive: &Drive, state: &str) -> bool {
    let fresh = drive.state.with_extension("json.new");
    std::fs::write(&fresh, state).is_ok() && std::fs::rename(&fresh, &drive.state).is_ok()
}

fn retry_pending() {
    let Some(drive) = DRIVE.get() else {
        return;
    };
    let Ok(mut pending) = drive.pending.lock() else {
        return;
    };
    let Some(state) = pending.take() else {
        return;
    };
    let Ok(mut last) = drive.last.lock() else {
        *pending = Some(state);
        return;
    };
    if put(drive, &state) {
        *last = state;
    } else {
        *pending = Some(state);
    }
}

static DRIVE: OnceLock<Drive> = OnceLock::new();

fn follow(commands: &Path, handle: &AppHandle<LiveApp>, stop: &StopSignal) {
    let mut offset = 0u64;
    let mut pending = String::new();
    while !stop.wait(POLL) {
        retry_pending();
        let Ok(mut file) = std::fs::File::open(commands) else {
            continue;
        };
        // Why: a commands file the driver truncated or wrote afresh is read
        // again from its start.
        if file.metadata().is_ok_and(|meta| meta.len() < offset) {
            offset = 0;
            pending.clear();
        }
        if file.seek(SeekFrom::Start(offset)).is_err() {
            continue;
        }
        let mut fresh = String::new();
        #[expect(
            clippy::verbose_file_reads,
            reason = "the read starts at the offset the seek moved to, which fs::read_to_string cannot"
        )]
        let Ok(read) = file.read_to_string(&mut fresh) else {
            continue;
        };
        offset += read as u64;
        pending.push_str(&fresh);
        while let Some(end) = pending.find('\n') {
            let line: String = pending.drain(..=end).collect();
            if let Some(scroll) = scroll_of(line.trim()) {
                tracing::debug!(?scroll, "the driver scrolls");
                handle.update(move |app, tx| match scroll {
                    Scroll::Reveal(part) => tx.scroll_into_view(part_key(app, &part)),
                    Scroll::Page { part, pages } => {
                        tx.scroll_page(part_key(app, &part), pages);
                    },
                });
                continue;
            }
            let keys = keys_of(line.trim());
            if keys.is_empty() {
                continue;
            }
            tracing::debug!(keys = keys.len(), "the driver types");
            handle.update(move |_, tx| {
                for key in keys {
                    tx.send_key(key);
                }
            });
        }
    }
}

// Why: the driven copy starts with its directory made and its command file
// empty, and a thread follows that file until its owner stops it.
pub fn start(dir: &Path, handle: AppHandle<LiveApp>) -> Result<OwnedThread, DriveError> {
    std::fs::create_dir_all(dir).map_err(|source| DriveError::Path {
        path: dir.to_path_buf(),
        source,
    })?;
    let commands = dir.join(COMMANDS_FILE);
    std::fs::write(&commands, b"").map_err(|source| DriveError::Path {
        path: commands.clone(),
        source,
    })?;
    let drive = Drive {
        state: dir.join(STATE_FILE),
        last: Mutex::new(String::new()),
        pending: Mutex::new(None),
    };
    if DRIVE.set(drive).is_err() {
        return Err(DriveError::StartedTwice);
    }
    OwnedThread::spawn("harness-drive", move |stop| {
        follow(&commands, &handle, stop);
    })
    .map_err(DriveError::Thread)
}

// Why: the view writes the state only when it differs from the last one
// written; without `--drive` this reads nothing and returns at once.
pub fn observe(app: &LiveApp, cx: &Cx<LiveApp>) {
    let Some(drive) = DRIVE.get() else {
        return;
    };
    let off = parts::unavailable(app);
    let rects = parts::drive_rects(app, cx, &off);
    let state = parts::drive_facts(app, &off, &rects).to_string();
    let Ok(mut pending) = drive.pending.lock() else {
        return;
    };
    let Ok(mut last) = drive.last.lock() else {
        return;
    };
    if *last == state {
        *pending = None;
        return;
    }
    if put(drive, &state) {
        *last = state;
        *pending = None;
    } else {
        *pending = Some(state);
    }
}
