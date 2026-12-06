//! The Artifacts section's state: every artifact a conversation holds and
//! how each one is looked at.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::body::{ArtifactBody, BodyKind, Value};
use super::edit::{EditNote, EditTarget};
use super::kept::{Kept, hash_kept};
use super::problem::ArtifactProblem;
use super::versions::Shelf;
use crate::row::RowRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SortDir {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Sorting {
    pub column: String,
    pub dir: SortDir,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Submit {
    #[default]
    Idle,
    Sending,
    Sent,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArtifactLook {
    pub expanded: bool,
    pub sort: Option<Sorting>,
    pub filter: String,
    pub draft: Vec<(String, Value)>,
    pub submit: Submit,
    pub copied: bool,
    pub edit: Editing,
    pub shelf: Shelf,
    pub versions_open: bool,
    pub preview: Option<u32>,
    pub kept: Kept,
}

// Why: one write in flight; before is put back if it is refused, landed
// holds what earlier writes of a chain already saved.
#[derive(Debug, Clone, PartialEq)]
pub struct Writing {
    pub base_version: u32,
    pub before: ArtifactBody,
    pub sent: ArtifactBody,
    pub notes: Vec<EditNote>,
    pub landed: Vec<EditNote>,
    pub landed_version: Option<u32>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Editing {
    pub open: Option<EditTarget>,
    pub writing: Option<Writing>,
    pub queued: Vec<EditNote>,
    pub refused: Option<ArtifactProblem>,
    pub stale_at: Option<u32>,
    pub saved: bool,
    pub queued_title: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Artifact {
    pub id: RowRef,
    pub title: String,
    pub kind: BodyKind,
    pub version: u32,
    pub body: Option<ArtifactBody>,
    pub look: ArtifactLook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Load {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(ArtifactProblem),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ArtifactState {
    pub conversation: Option<RowRef>,
    pub items: HashMap<RowRef, Artifact>,
    pub order: Vec<RowRef>,
    pub load: Load,
    pub list_open: bool,
    pub problem: Option<ArtifactProblem>,
    pub kept_load: Load,
}

impl ArtifactState {
    #[must_use]
    pub fn get(&self, id: &RowRef) -> Option<&Artifact> {
        self.items.get(id)
    }

    #[must_use]
    pub const fn count(&self) -> usize {
        self.order.len()
    }

    pub fn ordered(&self) -> impl Iterator<Item = &Artifact> {
        self.order.iter().filter_map(|id| self.items.get(id))
    }

    // Why: a new version whose form fields differ drops the draft.
    pub fn hold(&mut self, id: RowRef, title: String, version: u32, body: ArtifactBody) {
        let kind = body.kind();
        let Some(held) = self.items.get_mut(&id) else {
            self.order.push(id.clone());
            let mut look = ArtifactLook::default();
            look.shelf.keep(version, title.clone(), body.clone());
            self.items.insert(
                id.clone(),
                Artifact {
                    id,
                    title,
                    kind,
                    version,
                    body: Some(body),
                    look,
                },
            );
            return;
        };
        held.look.shelf.keep(version, title.clone(), body.clone());
        if held.look.edit.writing.is_some() {
            return;
        }
        if form_keys(held.body.as_ref()) != form_keys(Some(&body)) {
            held.look.draft.clear();
            held.look.submit = Submit::Idle;
        }
        if kind != held.kind {
            held.look.sort = None;
            held.look.filter.clear();
        }
        held.title = title;
        held.kind = kind;
        held.version = version;
        held.body = Some(body);
    }

    // Why: a transcript part names an artifact; it never lowers a version
    // and keeps any body already held.
    pub fn note(&mut self, id: RowRef, title: String, kind: BodyKind, version: u32) {
        if let Some(held) = self.items.get_mut(&id) {
            if version > held.version {
                held.version = version;
                held.title = title;
            }
            return;
        }
        self.order.push(id.clone());
        let look = ArtifactLook::default();
        self.items.insert(
            id.clone(),
            Artifact {
                id,
                title,
                kind,
                version,
                body: None,
                look,
            },
        );
    }

    pub fn forget(&mut self, id: &RowRef) {
        self.items.remove(id);
        self.order.retain(|held| held != id);
    }

    pub fn reset(&mut self, conversation: Option<RowRef>) {
        *self = Self {
            conversation,
            ..Self::default()
        };
    }

    // Why: a list drawn from this state rebuilds when this changes.
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.list_open.hash(&mut hasher);
        for art in self.ordered() {
            art.id.hash(&mut hasher);
            art.version.hash(&mut hasher);
            art.kind.hash(&mut hasher);
            art.body.is_some().hash(&mut hasher);
            hash_look(&art.look, &mut hasher);
        }
        format!("{:?}", self.problem).hash(&mut hasher);
        format!("{:?}", self.load).hash(&mut hasher);
        format!("{:?}", self.kept_load).hash(&mut hasher);
        hasher.finish()
    }
}

fn form_keys(body: Option<&ArtifactBody>) -> Option<Vec<&str>> {
    match body {
        Some(ArtifactBody::Form { fields, .. }) => {
            Some(fields.iter().map(|f| f.key.as_str()).collect())
        },
        _ => None,
    }
}

fn hash_look(look: &ArtifactLook, hasher: &mut DefaultHasher) {
    look.expanded.hash(hasher);
    look.sort.hash(hasher);
    look.filter.hash(hasher);
    look.submit.hash(hasher);
    look.copied.hash(hasher);
    look.edit.open.hash(hasher);
    look.edit.writing.is_some().hash(hasher);
    look.edit.queued.len().hash(hasher);
    look.edit.refused.hash(hasher);
    look.edit.stale_at.hash(hasher);
    look.edit.saved.hash(hasher);
    look.versions_open.hash(hasher);
    look.preview.hash(hasher);
    hash_kept(&look.kept, hasher);
    for version in look.shelf.versions() {
        version.hash(hasher);
    }
    for (key, value) in &look.draft {
        key.hash(hasher);
        hash_value(value, hasher);
    }
}

pub(crate) fn hash_value(value: &Value, hasher: &mut DefaultHasher) {
    match value {
        Value::Text(text) => (0u8, text).hash(hasher),
        Value::Number(number) => (1u8, number.to_bits()).hash(hasher),
        Value::Bool(on) => (2u8, on).hash(hasher),
        Value::Empty => 3u8.hash(hasher),
    }
}
