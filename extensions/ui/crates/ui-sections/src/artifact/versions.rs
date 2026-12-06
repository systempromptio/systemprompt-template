//! The versions of an artifact this run has seen.
//!
//! The store keeps only the
//! latest body, so older versions are held here, a few at a time; a version
//! a transcript names but this run never saw is listed as not held.

use super::body::{ArtifactBody, BodyKind};

#[derive(Debug, Clone, PartialEq)]
pub struct Shelved {
    pub version: u32,
    pub title: String,
    pub body: ArtifactBody,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shelf {
    held: Vec<Shelved>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionRef {
    pub version: u32,
    pub title: String,
    pub kind: BodyKind,
    pub held: bool,
    pub current: bool,
}

impl Shelf {
    pub const CAP: usize = 12;

    // Why: one entry per version, oldest first; past the cap the oldest go.
    pub fn keep(&mut self, version: u32, title: String, body: ArtifactBody) {
        let shelved = Shelved {
            version,
            title,
            body,
        };
        match self
            .held
            .binary_search_by_key(&version, |held| held.version)
        {
            Ok(at) => self.held[at] = shelved,
            Err(at) => self.held.insert(at, shelved),
        }
        while self.held.len() > Self::CAP {
            self.held.remove(0);
        }
    }

    #[must_use]
    pub fn get(&self, version: u32) -> Option<&Shelved> {
        self.held.iter().find(|held| held.version == version)
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.held.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    pub fn versions(&self) -> impl Iterator<Item = u32> + '_ {
        self.held.iter().map(|held| held.version)
    }

    // Why: newest first, from the latest known down to version 1; a version
    // not held borrows the nearest held title and kind.
    #[must_use]
    pub fn refs(&self, current: u32) -> Vec<VersionRef> {
        let top = self
            .held
            .last()
            .map_or(current, |held| held.version.max(current));
        let mut nearest = self.held.last();
        (1..=top)
            .rev()
            .filter_map(|version| {
                let found = self.get(version);
                if found.is_some() {
                    nearest = found;
                }
                let shown = found.or(nearest)?;
                Some(VersionRef {
                    version,
                    title: shown.title.clone(),
                    kind: shown.body.kind(),
                    held: found.is_some(),
                    current: version == current,
                })
            })
            .collect()
    }
}
