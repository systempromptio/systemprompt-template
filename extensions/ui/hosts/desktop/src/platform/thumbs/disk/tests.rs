//! The pictures on disk: one per document and revision, kept across starts,
//! a new revision replacing the old, the least recently used going past the
//! cap, and a file kept another way swept at start.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::super::ThumbKey;
use super::{DiskCache, SUFFIX};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("thumbs-{name}-{}", std::process::id()));
    // Why: discard-ok: a folder left by an earlier run is cleared; a missing one is
    // fine.
    let _cleared = std::fs::remove_dir_all(&dir);
    dir
}

fn key(document: &str, revision: &str) -> ThumbKey {
    ThumbKey {
        document: document.to_owned(),
        revision: revision.to_owned(),
    }
}

fn files(dir: &Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |read| read.flatten().count())
}

fn age(cache: &DiskCache, key: &ThumbKey, secs: u64) {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(cache.file(key))
        .unwrap_or_else(|e| panic!("{e}"));
    file.set_modified(SystemTime::now() - Duration::from_secs(secs))
        .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_picture_is_kept_across_starts_by_document_and_revision() {
    let dir = scratch("kept");
    let cache = DiskCache::new(dir.clone(), 1 << 20);
    assert_eq!(cache.read(&key("doc", "r1")), None);
    cache
        .keep(&key("doc", "r1"), b"one")
        .unwrap_or_else(|e| panic!("{e}"));
    let again = DiskCache::new(dir, 1 << 20);
    assert_eq!(again.read(&key("doc", "r1")), Some(b"one".to_vec()));
    assert_eq!(
        again.read(&key("doc", "r2")),
        None,
        "another revision has none"
    );
    assert_eq!(
        again.read(&key("other", "r1")),
        None,
        "another document has none"
    );
}

#[test]
fn a_new_revision_replaces_the_one_before_it_and_nothing_of_another_document() {
    let dir = scratch("replace");
    let cache = DiskCache::new(dir.clone(), 1 << 20);
    cache
        .keep(&key("doc", "r1"), b"one")
        .unwrap_or_else(|e| panic!("{e}"));
    cache
        .keep(&key("other", "r1"), b"two")
        .unwrap_or_else(|e| panic!("{e}"));
    cache
        .keep(&key("doc", "r2"), b"three")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(cache.read(&key("doc", "r1")), None);
    assert_eq!(cache.read(&key("doc", "r2")), Some(b"three".to_vec()));
    assert_eq!(cache.read(&key("other", "r1")), Some(b"two".to_vec()));
    assert_eq!(files(&dir), 2);
}

#[test]
fn past_the_cap_the_pictures_used_least_recently_go() {
    let dir = scratch("cap");
    let cache = DiskCache::new(dir, 10);
    cache
        .keep(&key("a", "r"), b"aaaa")
        .unwrap_or_else(|e| panic!("{e}"));
    age(&cache, &key("a", "r"), 300);
    cache
        .keep(&key("b", "r"), b"bbbb")
        .unwrap_or_else(|e| panic!("{e}"));
    age(&cache, &key("b", "r"), 200);
    assert!(cache.read(&key("a", "r")).is_some(), "a read is a use");
    cache
        .keep(&key("c", "r"), b"cccc")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        cache.read(&key("b", "r")),
        None,
        "the one used longest ago went"
    );
    assert!(cache.read(&key("a", "r")).is_some());
    assert!(cache.read(&key("c", "r")).is_some());
}

#[test]
fn the_picture_just_kept_stays_even_when_it_alone_is_past_the_cap() {
    let dir = scratch("alone");
    let cache = DiskCache::new(dir, 2);
    cache
        .keep(&key("a", "r"), b"too big")
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(cache.read(&key("a", "r")), Some(b"too big".to_vec()));
}

#[test]
fn forgetting_a_document_drops_every_picture_of_it_and_none_of_another() {
    let dir = scratch("forget");
    let cache = DiskCache::new(dir, 1 << 20);
    cache
        .keep(&key("a", "r"), b"a")
        .unwrap_or_else(|e| panic!("{e}"));
    cache
        .keep(&key("b", "r"), b"b")
        .unwrap_or_else(|e| panic!("{e}"));
    cache.forget("a");
    assert_eq!(cache.read(&key("a", "r")), None);
    assert!(cache.read(&key("b", "r")).is_some());
}

#[test]
fn a_file_kept_another_way_goes_at_start() {
    let dir = scratch("sweep");
    let cache = DiskCache::new(dir.clone(), 1 << 20);
    cache
        .keep(&key("a", "r"), b"a")
        .unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(dir.join("old-picture.jpg"), b"old").unwrap_or_else(|e| panic!("{e}"));
    cache.sweep();
    assert_eq!(files(&dir), 1);
    assert!(cache.read(&key("a", "r")).is_some());
    assert!(
        cache
            .file(&key("a", "r"))
            .to_string_lossy()
            .ends_with(SUFFIX)
    );
}
