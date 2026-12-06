//! `activity.jsonl`: one event per line, never rewritten. A line cut short
//! by a crash is skipped on reading, and the next append starts on a line of
//! its own so it is not glued to the broken one.

use std::fs::{self, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use systemprompt_device_members::routines::plans::Activity;

use super::{PlanError, PlanErrorKind, PlanLocks};

pub const ACTIVITY_FILE: &str = "activity.jsonl";

fn ends_cut(file: &mut fs::File) -> std::io::Result<bool> {
    let length = file.metadata()?.len();
    if length == 0 {
        return Ok(false);
    }
    file.seek(SeekFrom::Start(length - 1))?;
    let mut last = [0u8; 1];
    file.read_exact(&mut last)?;
    Ok(last[0] != b'\n')
}

pub fn append_activity(locks: &PlanLocks, dir: &Path, event: &Activity) -> Result<(), PlanError> {
    let path = dir.join(ACTIVITY_FILE);
    let io = |error: std::io::Error| PlanError::new(&path, PlanErrorKind::Io, &error);
    let line = serde_json::to_string(event)
        .map_err(|error| PlanError::new(&path, PlanErrorKind::Io, &error))?;
    locks.locked(dir, || {
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(&path)
            .map_err(io)?;
        let lead = if ends_cut(&mut file).map_err(io)? {
            "\n"
        } else {
            ""
        };
        file.write_all(format!("{lead}{line}\n").as_bytes())
            .map_err(io)
    })
}
