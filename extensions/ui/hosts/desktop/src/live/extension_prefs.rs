//! Each extension's own preferences as core's `SettingsAccess` reads them:
//! one JSON object per extension id, kept in one file under the state
//! directory and written whole on every change.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{Map, Value};
use systemprompt_harness::extension::{ExtensionId, SettingsAccess};
use tokio::sync::watch;

use super::paths::write_whole;

const FILE: &str = "extension-settings.json";

type Stored = BTreeMap<String, Map<String, Value>>;

#[derive(Debug)]
pub struct ExtensionPrefs {
    file: PathBuf,
    values: Mutex<Stored>,
    changes: watch::Sender<u64>,
}

impl ExtensionPrefs {
    // Why: a file that is missing or not this shape starts empty; an
    // extension then reads its own defaults.
    #[must_use]
    pub fn open(state: &std::path::Path) -> Self {
        let file = state.join(FILE);
        let values = std::fs::read(&file)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Stored>(&bytes).ok())
            .unwrap_or_default();
        Self {
            file,
            values: Mutex::new(values),
            changes: watch::Sender::new(0),
        }
    }

    fn save(&self, values: &Stored) {
        let written = serde_json::to_vec_pretty(values)
            .map_err(std::io::Error::from)
            .and_then(|bytes| write_whole(&self.file, &bytes));
        if let Err(error) = written {
            tracing::warn!(%error, file = %self.file.display(), "extension preferences not saved");
        }
    }
}

impl SettingsAccess for ExtensionPrefs {
    fn read(&self, extension: &ExtensionId) -> Option<Map<String, Value>> {
        let values = self.values.lock().ok()?;
        values.get(extension.as_str()).cloned()
    }

    fn write(&self, extension: &ExtensionId, values: Map<String, Value>) {
        let Ok(mut held) = self.values.lock() else {
            tracing::warn!(extension = %extension, "extension preferences are poisoned; not written");
            return;
        };
        held.insert(extension.as_str().to_owned(), values);
        self.save(&held);
        drop(held);
        self.changes.send_modify(|n| *n = n.wrapping_add(1));
    }

    fn changes(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }
}
