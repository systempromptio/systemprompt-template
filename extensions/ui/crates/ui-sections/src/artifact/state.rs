//! The Artifacts section's state: every artifact a conversation holds and
//! how each one is looked at.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::body::{Body, BodyKind, Value};
use super::problem::ArtifactProblem;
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
pub struct Look {
    pub expanded: bool,
    pub sort: Option<Sorting>,
    pub filter: String,
    pub draft: Vec<(String, Value)>,
    pub submit: Submit,
    pub copied: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Artifact {
    pub id: RowRef,
    pub title: String,
    pub kind: BodyKind,
    pub version: u32,
    pub body: Option<Body>,
    pub look: Look,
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
}

impl ArtifactState {
    #[must_use]
    pub fn get(&self, id: &RowRef) -> Option<&Artifact> {
        self.items.get(id)
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.order.len()
    }

    pub fn ordered(&self) -> impl Iterator<Item = &Artifact> {
        self.order.iter().filter_map(|id| self.items.get(id))
    }

    // Why: a new version whose form fields differ drops the draft.
    pub fn hold(&mut self, id: RowRef, title: String, version: u32, body: Body) {
        let kind = body.kind();
        let Some(held) = self.items.get_mut(&id) else {
            self.order.push(id.clone());
            let look = Look::default();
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
        let look = Look::default();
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
        hasher.finish()
    }
}

fn form_keys(body: Option<&Body>) -> Option<Vec<&str>> {
    match body {
        Some(Body::Form { fields, .. }) => Some(fields.iter().map(|f| f.key.as_str()).collect()),
        _ => None,
    }
}

fn hash_look(look: &Look, hasher: &mut DefaultHasher) {
    look.expanded.hash(hasher);
    look.sort.hash(hasher);
    look.filter.hash(hasher);
    look.submit.hash(hasher);
    look.copied.hash(hasher);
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
