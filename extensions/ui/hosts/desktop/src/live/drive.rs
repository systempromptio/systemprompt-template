//! The driven copy: with `--drive <dir>` the live window tells a test driver
//! where its named parts are and takes typed keys from it, so a script can
//! walk the real window with no person in it (`scripts/harness/walk`).
//!
//! The window writes `<dir>/state.json` whenever what it says changes: the
//! rectangle, in window points, of each part the walk presses or waits for,
//! and a few facts of the app's state (a run going, the gate up, the picker
//! open, the calls in the dock). It reads `<dir>/commands.jsonl` as the
//! driver appends to it: `{"text": "..."}` types into the focused field and
//! `{"key": "Enter"}` presses a named key, both through Rune's own key
//! routing. Presses of the pointer are the driver's: it posts them to this
//! window as the system would. Nothing here runs without the flag.

use std::collections::BTreeMap;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use systemprompt_ui_views::components::theme::rune::edit::Mods;
use systemprompt_ui_views::components::theme::rune::{AppHandle, Cx, Key, KeyEvent};

use super::LiveApp;

const STATE_FILE: &str = "state.json";
const COMMANDS_FILE: &str = "commands.jsonl";
const POLL: Duration = Duration::from_millis(40);

// Why: the parts a walk presses or waits for, by the keys the views give
// them. A part that is not drawn is left out of the state.
const PARTS: &[&str] = &[
    "window",
    "frame",
    "titlebar",
    "toggle-sidebar",
    "project-switcher",
    "sidebar",
    "search-field",
    "new-session",
    "sessions-failed",
    "sidebar-foot",
    "sync",
    "account",
    "destination-settings",
    "session-header",
    "transcript",
    "reply-pending",
    "new-below",
    "empty-session",
    "composer",
    "composer-input",
    "model-chip",
    "send",
    "dock",
    "picker-panel",
    "picker-search",
    "signin",
    "signin-card",
];

struct Drive {
    state: PathBuf,
    last: Mutex<String>,
}

static DRIVE: OnceLock<Drive> = OnceLock::new();

fn named(name: &str) -> Option<Key> {
    Some(match name {
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Tab" => Key::Tab,
        "Backspace" => Key::Backspace,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Left" => Key::Left,
        "Right" => Key::Right,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        _ => return None,
    })
}

/// The keys one command line asks for; a line that is not understood is
/// logged and asks for none.
#[must_use]
pub fn keys_of(line: &str) -> Vec<KeyEvent> {
    let press = |key| KeyEvent {
        key,
        mods: Mods::default(),
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
        tracing::warn!(line, "a drive command is not JSON");
        return Vec::new();
    };
    if let Some(text) = value.get("text").and_then(|t| t.as_str()) {
        return text.chars().map(|c| press(Key::Text(c.to_string()))).collect();
    }
    match value.get("key").and_then(|k| k.as_str()).and_then(named) {
        Some(key) => vec![press(key)],
        None => {
            tracing::warn!(line, "a drive command names no text and no known key");
            Vec::new()
        },
    }
}

fn follow(commands: &Path, handle: &AppHandle<LiveApp>) {
    let mut offset = 0_u64;
    let mut pending = String::new();
    loop {
        std::thread::sleep(POLL);
        let Ok(mut file) = std::fs::File::open(commands) else {
            continue;
        };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            continue;
        }
        let mut fresh = String::new();
        let Ok(read) = file.read_to_string(&mut fresh) else {
            continue;
        };
        offset += read as u64;
        pending.push_str(&fresh);
        while let Some(end) = pending.find('\n') {
            let line: String = pending.drain(..=end).collect();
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

/// Starts the driven copy: the directory is made, the command file starts
/// empty and a thread follows it for the life of the process.
pub fn start(dir: &Path, handle: AppHandle<LiveApp>) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("--drive {}: {e}", dir.display()))?;
    let commands = dir.join(COMMANDS_FILE);
    std::fs::write(&commands, b"").map_err(|e| format!("--drive {}: {e}", commands.display()))?;
    DRIVE
        .set(Drive {
            state: dir.join(STATE_FILE),
            last: Mutex::new(String::new()),
        })
        .map_err(|_| "the driven copy was started twice".to_owned())?;
    std::thread::Builder::new()
        .name("harness-drive".to_owned())
        .spawn(move || follow(&commands, &handle))
        .map_err(|e| format!("the drive thread did not start: {e}"))?;
    Ok(())
}

/// Called by the view: writes the state when it differs from the last one
/// written. Without `--drive` it reads nothing and returns at once.
pub fn observe(app: &LiveApp, cx: &Cx<LiveApp>) {
    let Some(drive) = DRIVE.get() else {
        return;
    };
    let mut rects: BTreeMap<String, [f32; 4]> = BTreeMap::new();
    let mut read = |key: String| {
        if let Some(rect) = cx.layout(&key) {
            rects.insert(key, rect);
        }
    };
    for part in PARTS {
        read((*part).to_owned());
    }
    let mut docked: Vec<&String> = app.docked.iter().collect();
    docked.sort();
    for call in &docked {
        read(format!("approve-{call}"));
        read(format!("deny-{call}"));
    }
    for model in &app.models {
        read(format!("picker-option-{}", model.id));
    }
    let state = serde_json::json!({
        "rects": rects,
        "busy": app.open.as_ref().is_some_and(super::OpenSession::is_busy),
        "open": app.open.is_some(),
        "gate": app.gate.is_some(),
        "picker": app.picker.kind().is_some(),
        "docked": docked,
        "model": app.model_name(),
    })
    .to_string();
    let Ok(mut last) = drive.last.lock() else {
        return;
    };
    if *last == state {
        return;
    }
    // Why: the driver never reads half a file: the state is written beside
    // its place and moved over it.
    let fresh = drive.state.with_extension("json.new");
    if std::fs::write(&fresh, &state).is_ok() && std::fs::rename(&fresh, &drive.state).is_ok() {
        *last = state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_line_is_text_or_a_named_key() {
        let typed = keys_of(r#"{"text": "hi"}"#);
        assert_eq!(typed.len(), 2);
        assert!(matches!(&typed[0].key, Key::Text(t) if t == "h"));
        assert!(matches!(keys_of(r#"{"key": "Enter"}"#)[..], [KeyEvent { key: Key::Enter, .. }]));
        assert!(keys_of(r#"{"key": "Hyper"}"#).is_empty());
        assert!(keys_of("not json").is_empty());
    }
}
