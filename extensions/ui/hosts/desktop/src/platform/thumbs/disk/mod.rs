//! The pictures kept on disk across starts, one file per document and
//! revision, and the cache's size held under a cap by letting the pictures
//! used least recently go. A new revision replaces the ones before it; a
//! file kept another way (another suffix) goes when the cache is swept.

use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io};

use super::ThumbKey;

pub const CAP: u64 = 50 * 1024 * 1024;

const SUFFIX: &str = ".v1.thumb";

// Why: a stable name for any text, the same on every start and platform
// (the standard library's own hashers promise neither).
fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

// Why: the revisions of one document share its prefix, so a new one finds
// the old ones by it.
fn prefix(document: &str) -> String {
    format!("{:016x}-", fnv(document))
}

fn name(key: &ThumbKey) -> String {
    format!(
        "{}{:016x}{SUFFIX}",
        prefix(&key.document),
        fnv(&key.revision)
    )
}

// Why: the folder the pictures are kept in, and the size it is held under.
#[derive(Debug, Clone)]
pub struct DiskCache {
    dir: PathBuf,
    cap: u64,
}

impl DiskCache {
    #[must_use]
    pub const fn new(dir: PathBuf, cap: u64) -> Self {
        Self { dir, cap }
    }

    fn file(&self, key: &ThumbKey) -> PathBuf {
        self.dir.join(name(key))
    }

    // Why: a read is a use; the file's time keeps the order of use across
    // starts.
    #[must_use]
    pub fn read(&self, key: &ThumbKey) -> Option<Vec<u8>> {
        let path = self.file(key);
        let bytes = fs::read(&path).ok()?;
        touch(&path);
        Some(bytes)
    }

    pub fn keep(&self, key: &ThumbKey, bytes: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let path = self.file(key);
        let partial = path.with_extension("partial");
        fs::write(&partial, bytes)?;
        fs::rename(&partial, &path)?;
        let keep = name(key);
        let before = prefix(&key.document);
        for (found, _, _) in self.entries() {
            if found != keep && found.starts_with(&before) {
                remove(&self.dir.join(found));
            }
        }
        self.trim(&keep);
        Ok(())
    }

    pub fn forget(&self, document: &str) {
        let before = prefix(document);
        for (found, _, _) in self.entries() {
            if found.starts_with(&before) {
                remove(&self.dir.join(found));
            }
        }
    }

    // Why: what an older build kept another way goes at start.
    pub fn sweep(&self) {
        let Ok(read) = fs::read_dir(&self.dir) else {
            return;
        };
        for entry in read.flatten() {
            let found = entry.file_name().to_string_lossy().into_owned();
            if !found.ends_with(SUFFIX) {
                remove(&entry.path());
            }
        }
    }

    fn entries(&self) -> Vec<(String, u64, SystemTime)> {
        let Ok(read) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        read.flatten()
            .filter_map(|entry| {
                let found = entry.file_name().to_string_lossy().into_owned();
                let meta = entry.metadata().ok()?;
                let used = meta.modified().ok()?;
                found.ends_with(SUFFIX).then_some((found, meta.len(), used))
            })
            .collect()
    }

    // Why: past the cap the pictures used least recently go, the one just
    // kept never.
    fn trim(&self, keep: &str) {
        let mut entries = self.entries();
        entries.sort_by_key(|(_, _, used)| std::cmp::Reverse(*used));
        let mut total = 0u64;
        for (found, size, _) in entries {
            total = total.saturating_add(size);
            if total > self.cap && found != keep {
                remove(&self.dir.join(found));
            }
        }
    }
}

fn touch(path: &Path) {
    let opened = fs::OpenOptions::new().write(true).open(path);
    if let Ok(file) = opened {
        // Why: discard-ok: a picture whose time could not be moved is only used earlier
        // than it was.
        let _moved = file.set_modified(SystemTime::now());
    }
}

fn remove(path: &Path) {
    // Why: discard-ok: a file that cannot be removed is only litter the next sweep
    // finds.
    let _gone = fs::remove_file(path);
}

#[cfg(test)]
mod tests;
