//! A process group a check started, recorded with a spawn marker that the
//! next start reads again before it signals the group, so a recorded id that
//! now names another process is never signalled.
//!
//! On Linux the marker is the boot id with the leader's `starttime` from
//! `/proc/<pid>/stat`, and the leader must still lead its group. On other
//! Unix it is the leader's start time from `/bin/ps` (one-second
//! resolution), again only while it leads its group. Windows offers no
//! marker here, so a recorded group is never signalled there. A group whose
//! leader has exited cannot be verified and is not signalled.

use serde::{Deserialize, Serialize};

use super::kill_group;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpawnMark(String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupMark {
    pub group: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<SpawnMark>,
}

#[derive(Debug, thiserror::Error)]
pub enum MarkError {
    #[error("process {pid} could not be read")]
    Read {
        pid: u32,
        #[source]
        source: std::io::Error,
    },
    #[error("process {pid} gave no start time")]
    Unreadable { pid: u32 },
    #[error("process {pid} does not lead its process group")]
    NotLeader { pid: u32 },
    #[error("this platform offers no spawn marker")]
    Unsupported,
}

#[derive(Debug, thiserror::Error)]
pub enum StaleGroup {
    #[error("group {group} was recorded without a spawn marker")]
    Unmarked { group: u32 },
    #[error("group {group} could not be verified")]
    Unverifiable {
        group: u32,
        #[source]
        source: Box<MarkError>,
    },
    #[error("group {group} now names a process this runner did not start")]
    NotOurs { group: u32 },
    #[error("group {group} could not be signalled")]
    Signal {
        group: u32,
        #[source]
        source: std::io::Error,
    },
}

impl StaleGroup {
    pub const fn may_be_left_running(&self) -> bool {
        matches!(
            self,
            Self::Unmarked { .. } | Self::Unverifiable { .. } | Self::Signal { .. }
        )
    }
}

pub fn spawn_mark(pid: u32) -> Result<SpawnMark, MarkError> {
    platform::mark(pid)
}

pub fn stop_recorded(recorded: &GroupMark) -> Result<(), StaleGroup> {
    let group = recorded.group;
    let Some(mark) = &recorded.mark else {
        return Err(StaleGroup::Unmarked { group });
    };
    let now = spawn_mark(group).map_err(|source| StaleGroup::Unverifiable {
        group,
        source: Box::new(source),
    })?;
    if now != *mark {
        return Err(StaleGroup::NotOurs { group });
    }
    kill_group(group).map_err(|source| StaleGroup::Signal { group, source })
}

#[cfg(target_os = "linux")]
mod platform {
    use super::{MarkError, SpawnMark};

    pub(super) fn mark(pid: u32) -> Result<SpawnMark, MarkError> {
        let read = |path: &str| {
            std::fs::read_to_string(path).map_err(|source| MarkError::Read { pid, source })
        };
        let stat = read(&format!("/proc/{pid}/stat"))?;
        let boot = read("/proc/sys/kernel/random/boot_id")?;
        let fields: Vec<&str> = stat
            .rsplit_once(')')
            .map(|(_, rest)| rest.split_whitespace().collect())
            .ok_or(MarkError::Unreadable { pid })?;
        let (Some(group), Some(started)) = (fields.get(2), fields.get(19)) else {
            return Err(MarkError::Unreadable { pid });
        };
        if *group != pid.to_string() {
            return Err(MarkError::NotLeader { pid });
        }
        Ok(SpawnMark(format!("{}:{started}", boot.trim())))
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
mod platform {
    use super::{MarkError, SpawnMark};

    pub(super) fn mark(pid: u32) -> Result<SpawnMark, MarkError> {
        let out = std::process::Command::new("/bin/ps")
            .args(["-o", "pgid=,lstart=", "-p", &pid.to_string()])
            .env("LC_ALL", "C")
            .output()
            .map_err(|source| MarkError::Read { pid, source })?;
        if !out.status.success() {
            return Err(MarkError::Unreadable { pid });
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let Some((group, started)) = text.trim().split_once(char::is_whitespace) else {
            return Err(MarkError::Unreadable { pid });
        };
        if group != pid.to_string() {
            return Err(MarkError::NotLeader { pid });
        }
        let started = started.trim();
        if started.is_empty() {
            return Err(MarkError::Unreadable { pid });
        }
        Ok(SpawnMark(started.to_owned()))
    }
}

#[cfg(not(unix))]
mod platform {
    use super::{MarkError, SpawnMark};

    pub(super) const fn mark(_pid: u32) -> Result<SpawnMark, MarkError> {
        Err(MarkError::Unsupported)
    }
}
