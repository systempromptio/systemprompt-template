//! A command check: a fixed shell invocation whose only argument is the
//! approved text, in its own process group, with one log per round. On a
//! timeout the whole group is stopped; on POSIX the group is stopped after
//! every run too, so nothing a check left in the background outlives it.

use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use super::{CheckOutcome, GroupMark, MarkError, TAIL_LINES, spawn_mark};
use crate::reason::{Reason, code};
use crate::runner::RunsError;

// Why: the runner records each check's process group in runs.json with its
// spawn marker, so a restart stops a check the last run left behind.
pub trait CheckWatch: Send + Sync {
    fn started(&self, recorded: GroupMark) -> Result<(), RunsError>;
    fn ended(&self, group: u32) -> Result<(), RunsError>;
}

pub const fn kills(windows: bool, timed_out: bool, running: bool) -> bool {
    !windows || (timed_out && running)
}

// Why: Windows programs are started by absolute path so neither PATH nor
// the application's own folder can stand in for them; resolving the system
// folder through GetSystemDirectoryW needs unsafe code the workspace denies.
const SYSTEM32: &str = r"C:\Windows\System32";

// Why: a group already empty (ESRCH) is not an error.
#[cfg(unix)]
pub fn kill_group(group: u32) -> std::io::Result<()> {
    use rustix::process::{Pid, Signal, kill_process_group};
    let raw = i32::try_from(group).map_err(std::io::Error::other)?;
    let pid =
        Pid::from_raw(raw).ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    match kill_process_group(pid, Signal::KILL) {
        Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

// Why: taskkill exits non-zero for a tree that is already gone, so only a
// failure to start it is an error.
#[cfg(not(unix))]
pub fn kill_group(group: u32) -> std::io::Result<()> {
    std::process::Command::new(Path::new(SYSTEM32).join("taskkill.exe"))
        .args(["/pid", &group.to_string(), "/t", "/f"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(drop)
}

fn marked(group: u32) -> GroupMark {
    let mark = match spawn_mark(group) {
        Ok(mark) => Some(mark),
        Err(MarkError::Unsupported) => None,
        Err(fault) => {
            tracing::warn!(%fault, group, "the check's group is recorded unmarked; no restart signals it");
            None
        },
    };
    GroupMark { group, mark }
}

fn command_for(text: &str) -> Command {
    if cfg!(windows) {
        let mut command = Command::new(Path::new(SYSTEM32).join("cmd.exe"));
        command.args(["/d", "/s", "/c", text]);
        command
    } else {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", text]);
        command
    }
}

fn tail_of(log: &Path) -> std::io::Result<String> {
    let text = fs::read_to_string(log)?;
    let lines: Vec<&str> = text.trim_end().lines().collect();
    let from = lines.len().saturating_sub(TAIL_LINES);
    Ok(lines[from..].join("\n"))
}

fn open_log(log: &Path) -> std::io::Result<File> {
    if let Some(parent) = log.parent() {
        fs::create_dir_all(parent)?;
    }
    File::create(log)
}

pub async fn shell(
    text: &str,
    folder: &Path,
    log: &Path,
    seconds: u64,
    watch: &dyn CheckWatch,
) -> CheckOutcome {
    let mut file = match open_log(log) {
        Ok(file) => file,
        Err(error) => {
            let reason = Reason::code(code::LOG).with("file", &error);
            return CheckOutcome::Unrunnable { reason, tail: None };
        },
    };
    let ran = run_logged(text, folder, &mut file, seconds, watch).await;
    drop(file);
    let tail = match tail_of(log) {
        Ok(tail) => tail,
        Err(error) => {
            let reason = Reason::code(code::LOG).with("file", &error);
            return CheckOutcome::Unrunnable { reason, tail: None };
        },
    };
    match ran {
        Err(error) => CheckOutcome::Unrunnable {
            reason: Reason::code(code::COULD_NOT_START).with("error", &error),
            tail: Some(tail),
        },
        Ok(None) => CheckOutcome::Unrunnable {
            reason: Reason::code(code::TIMED_OUT).with("seconds", &seconds),
            tail: Some(tail),
        },
        Ok(Some(exit @ Some(126 | 127))) => CheckOutcome::Unrunnable {
            reason: Reason::code(if exit == Some(127) {
                code::NOT_FOUND
            } else {
                code::NOT_EXECUTABLE
            })
            .with("code", &exit.unwrap_or_default()),
            tail: Some(tail),
        },
        Ok(Some(exit)) => CheckOutcome::Ran {
            pass: exit == Some(0),
            exit,
            log: log.to_path_buf(),
            tail,
        },
    }
}

// Why: Ok(None) is a timeout; Ok(Some(None)) a signal from elsewhere ended it.
async fn run_logged(
    text: &str,
    folder: &Path,
    file: &mut File,
    seconds: u64,
    watch: &dyn CheckWatch,
) -> std::io::Result<Option<Option<i32>>> {
    writeln!(file, "$ {text}")?;
    let mut command = command_for(text);
    command
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::from(file.try_clone()?))
        .stderr(Stdio::from(file.try_clone()?))
        .kill_on_drop(true);
    #[cfg(unix)]
    command.process_group(0);
    let mut child = command.spawn()?;
    let group = child.id();
    if let Some(group) = group
        && let Err(error) = watch.started(marked(group))
    {
        kill_group(group)?;
        return Err(std::io::Error::other(error));
    }
    let waited = tokio::time::timeout(Duration::from_secs(seconds), child.wait()).await;
    let timed_out = waited.is_err();
    let running = matches!(child.try_wait(), Ok(None));
    if let Some(group) = group
        && kills(cfg!(windows), timed_out, running)
    {
        kill_group(group)?;
    }
    let status = match waited {
        Ok(status) => Some(status?),
        Err(_elapsed) => {
            // Why: discard-ok: the group was stopped; this only reaps the shell.
            let _reaped = child.wait().await;
            None
        },
    };
    if let Some(group) = group {
        watch.ended(group).map_err(std::io::Error::other)?;
    }
    match status {
        None => {
            writeln!(
                file,
                "\n[plans] timed out after {seconds}s: the process tree was stopped"
            )?;
            Ok(None)
        },
        Some(status) => {
            let code = status.code();
            writeln!(
                file,
                "\n[plans] exit {}",
                code.map_or_else(|| "signal".to_owned(), |code| code.to_string())
            )?;
            Ok(Some(code))
        },
    }
}
