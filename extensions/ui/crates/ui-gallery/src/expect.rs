//! A story's expectation: the nodes a reader must find, with role, label and
//! the states that matter, and the Tab order. Stored as
//! `expect/<component>/<state>.expect.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
// JSON: the accessibility tree is the toolkit's own JSON dump, walked here.
use serde_json::Value;

use crate::error::GalleryError;
use crate::story::Story;
use crate::tour::Capture;

pub const SUFFIX: &str = ".expect.json";

// Why: roles that only group or lay out; a node with one of them says nothing
// a reader acts on, so a generated expectation leaves it out unless it is the
// story's subject.
const QUIET_ROLES: &[&str] = &["generic", "none", "unknown", "group", "label", "text"];

/// A state a story can pin. `busy` is read from the accessibility tree API,
/// since the JSON dump at this pin leaves it out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flag {
    Disabled,
    Checked,
    Mixed,
    Selected,
    Expanded,
    Invalid,
    Busy,
}

const FLAGS: [Flag; 7] = [
    Flag::Disabled,
    Flag::Checked,
    Flag::Mixed,
    Flag::Selected,
    Flag::Expanded,
    Flag::Invalid,
    Flag::Busy,
];

impl Flag {
    const fn word(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Checked => "checked",
            Self::Mixed => "mixed",
            Self::Selected => "selected",
            Self::Expanded => "expanded",
            Self::Invalid => "invalid",
            Self::Busy => "busy",
        }
    }

    fn on(self, node: &Value, busy: &BTreeSet<String>) -> bool {
        if self == Self::Busy {
            return key(node).is_some_and(|k| busy.contains(k));
        }
        node.get("states")
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().any(|s| s == self.word()))
    }
}

/// One node a reader must find, by its key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeExpect {
    pub key: String,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<Flag, bool>,
}

/// What one story must show to a reader in every cell of the matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expectation {
    pub story: String,
    pub purpose: String,
    pub nodes: Vec<NodeExpect>,
    pub focus: Vec<String>,
}

pub fn path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}{SUFFIX}"))
}

fn key(node: &Value) -> Option<&str> {
    node.get("key").and_then(Value::as_str)
}

fn field<'a>(node: &'a Value, name: &str) -> Option<&'a str> {
    node.get(name).and_then(Value::as_str)
}

fn walk<'a>(node: &'a Value, out: &mut Vec<&'a Value>) {
    out.push(node);
    for child in node
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        walk(child, out);
    }
}

// Why: Rune leaves static parts (a separator) out of the accessibility tree;
// the element list still has them with role and label, so a node missing
// from the tree is looked up there.
fn find(got: &Capture, wanted: &str) -> Option<Value> {
    let mut all = Vec::new();
    walk(&got.tree, &mut all);
    all.into_iter()
        .find(|n| key(n) == Some(wanted))
        .cloned()
        .or_else(|| got.elements.get(wanted).cloned())
}

fn describe(node: &Value, flags: &[Flag], busy: &BTreeSet<String>, every: bool) -> NodeExpect {
    let states = flags
        .iter()
        .map(|&f| (f, f.on(node, busy)))
        .filter(|&(_, on)| every || on)
        .collect();
    NodeExpect {
        key: key(node).unwrap_or_default().to_owned(),
        role: field(node, "role").unwrap_or_default().to_owned(),
        label: field(node, "name").map(str::to_owned),
        states,
    }
}

impl Expectation {
    // Why: the subject carries every flag, true or false, so a story pins
    // what it is about and what it is not; other nodes carry only the flags
    // that are on, and nodes that only lay out are left out.
    pub fn from_capture(story: &Story, got: &Capture) -> Result<Self, GalleryError> {
        let subject = find(got, story.subject)
            .ok_or_else(|| GalleryError::NoSubject(story.subject.to_owned()))?;
        let mut nodes = vec![describe(&subject, &FLAGS, &got.busy, true)];
        let mut all = Vec::new();
        walk(&got.tree, &mut all);
        // Why: a key repeated in one tree (a split diff's two sides) names no
        // one node, so it is left out rather than matched by position.
        let repeated = |k: &str| all.iter().filter(|n| key(n) == Some(k)).count() > 1;
        for node in &all {
            let Some(k) = key(node) else { continue };
            if repeated(k) {
                continue;
            }
            let role = field(node, "role").unwrap_or_default();
            if k.starts_with("kit-")
                || QUIET_ROLES.contains(&role)
                || nodes.iter().any(|n| n.key == k)
            {
                continue;
            }
            nodes.push(describe(node, &FLAGS, &got.busy, false));
        }
        Ok(Self {
            story: story.id.to_owned(),
            purpose: story.purpose.to_owned(),
            nodes,
            focus: got.focus.clone(),
        })
    }

    pub fn load(path: &Path) -> Result<Self, GalleryError> {
        let text = fs::read_to_string(path).map_err(GalleryError::io(path))?;
        serde_json::from_str(&text).map_err(GalleryError::json(path))
    }

    pub fn save(&self, path: &Path) -> Result<(), GalleryError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(GalleryError::io(dir))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(GalleryError::json(path))?;
        fs::write(path, text + "\n").map_err(GalleryError::io(path))
    }

    // Why: the first failing assertion is the one reported; the rest of the
    // story usually fails for the same reason.
    pub fn check(&self, got: &Capture) -> Result<(), String> {
        for want in &self.nodes {
            let node =
                find(got, &want.key).ok_or_else(|| format!("node {:?} is missing", want.key))?;
            let node = &node;
            let role = field(node, "role").unwrap_or_default();
            if role != want.role {
                return Err(format!(
                    "node {:?}: role {role:?}, expected {:?}",
                    want.key, want.role
                ));
            }
            if let Some(label) = &want.label {
                let name = field(node, "name");
                if name != Some(label.as_str()) {
                    return Err(format!(
                        "node {:?}: label {name:?}, expected {label:?}",
                        want.key
                    ));
                }
            }
            for (&flag, &on) in &want.states {
                if flag.on(node, &got.busy) != on {
                    let word = flag.word();
                    let is = if on { "is not" } else { "is" };
                    return Err(format!("node {:?} {is} {word}", want.key));
                }
            }
        }
        if got.focus != self.focus {
            return Err(format!(
                "focus order {:?}, expected {:?}",
                got.focus, self.focus
            ));
        }
        Ok(())
    }
}
