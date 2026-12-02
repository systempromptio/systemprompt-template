//! A subject's expectation: the nodes a reader must find, with role, label and
//! the states that matter, the Tab order and the hand-written rules.
//!
//! Stored as `<dir>/<id>.expect.json`; the gallery's `<id>` is
//! `<component>/<state>`, the desktop host's `<group>/<state>`.

use crate::error::RuleViolation;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
// JSON: the accessibility tree is the toolkit's own JSON dump, walked here.
use serde_json::Value;

use crate::capture::Capture;
use crate::error::TourError;
use crate::rules::Rule;
use crate::tree::{self, key};

pub const SUFFIX: &str = ".expect.json";

// Why: roles that only group or lay out; a node with one of them says nothing
// a reader acts on, so a generated expectation leaves it out unless it is the
// subject.
const QUIET_ROLES: &[&str] = &["generic", "none", "unknown", "group", "label", "text"];

const SEPARATOR: &str = "separator";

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

/// One node a reader must find, by its key or, where Rune repeats a key, by its
/// keyed ancestors joined with `/`.
///
/// `outside_tree` marks a node Rune keeps out of the accessibility tree (a
/// static separator), found in its element list instead; every other node must
/// be in the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeExpect {
    pub key: String,
    pub role: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<Flag, bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub outside_tree: bool,
}

/// What one subject must show to a reader in every cell of the matrix, and the
/// rules its parts and focus must keep.
///
/// The rules are written by hand and an update keeps them; the native rules
/// (`native`) hold for every subject and are checked last, unlisted. The JSON
/// key `story` holds the subject's id, a gallery story or a desktop state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expectation {
    #[serde(rename = "story")]
    pub id: String,
    pub purpose: String,
    pub nodes: Vec<NodeExpect>,
    pub focus: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layout: Vec<Rule>,
}

/// What an expectation is written about: the id, the key of the element it
/// is about, whose every tracked state it pins, and what it shows.
#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_field_names,
    reason = "the subject field is the element the state is about"
)]
pub struct Subject<'a> {
    pub id: &'a str,
    pub subject: &'a str,
    pub purpose: &'a str,
}

pub fn path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}{SUFFIX}"))
}

fn field<'a>(node: &'a Value, name: &str) -> Option<&'a str> {
    node.get(name).and_then(Value::as_str)
}

// Why: Rune leaves static parts (a separator) out of the accessibility tree;
// the element list still has them with role and label, so a bare key missing
// from the tree is looked up there, and the bool says which one held it.
fn find(got: &Capture, wanted: &str) -> Option<(Value, bool)> {
    let all = tree::keyed(&got.tree);
    if let Some(node) = tree::lookup(&all, wanted) {
        return Some((node.clone(), true));
    }
    if wanted.contains('/') {
        return None;
    }
    got.elements.get(wanted).map(|n| (n.clone(), false))
}

fn describe(
    name: String,
    (node, in_tree): (&Value, bool),
    flags: &[Flag],
    busy: &BTreeSet<String>,
    every: bool,
) -> NodeExpect {
    let states = flags
        .iter()
        .map(|&f| (f, f.on(node, busy)))
        .filter(|&(_, on)| every || on)
        .collect();
    NodeExpect {
        key: name,
        role: field(node, "role").unwrap_or_default().to_owned(),
        label: field(node, "name").map(str::to_owned),
        states,
        outside_tree: !in_tree,
    }
}

impl Expectation {
    // Why: the subject carries every flag, true or false, so an expectation
    // pins what it is about and what it is not; other nodes carry only the flags
    // that are on, and nodes that only lay out are left out.
    pub fn from_capture(story: &Subject<'_>, got: &Capture) -> Result<Self, TourError> {
        let (subject, in_tree) = find(got, story.subject)
            .ok_or_else(|| TourError::NoSubject(story.subject.to_owned()))?;
        let mut nodes = vec![describe(
            story.subject.to_owned(),
            (&subject, in_tree),
            &FLAGS,
            &got.busy,
            true,
        )];
        let all = tree::keyed(&got.tree);
        for keyed in &all {
            let Some(name) = keyed.name(&all) else {
                continue;
            };
            let role = field(keyed.node, "role").unwrap_or_default();
            let bare = keyed.chain.last().copied().unwrap_or_default();
            if bare.starts_with("kit-")
                || QUIET_ROLES.contains(&role)
                || nodes.iter().any(|n| n.key == name || n.key == bare)
            {
                continue;
            }
            nodes.push(describe(name, (keyed.node, true), &FLAGS, &got.busy, false));
        }
        // Why: Rune keeps a static separator out of the tree whatever its
        // key, so a keyed one is pinned from the element list.
        for (key, node) in &got.elements {
            let separator = field(node, "role") == Some(SEPARATOR);
            if separator && !nodes.iter().any(|n| &n.key == key) {
                nodes.push(describe(
                    key.clone(),
                    (node, false),
                    &FLAGS,
                    &got.busy,
                    false,
                ));
            }
        }
        Ok(Self {
            id: story.id.to_owned(),
            purpose: story.purpose.to_owned(),
            nodes,
            focus: got.focus.clone(),
            layout: Vec::new(),
        })
    }

    pub fn load(path: &Path) -> Result<Self, TourError> {
        let text = fs::read_to_string(path).map_err(TourError::io(path))?;
        serde_json::from_str(&text).map_err(TourError::json(path))
    }

    pub fn save(&self, path: &Path) -> Result<(), TourError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(TourError::io(dir))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(TourError::json(path))?;
        fs::write(path, text + "\n").map_err(TourError::io(path))
    }

    // Why: the first failing assertion is the one reported; the rest of the
    // subject usually fails for the same reason.
    pub fn check(&self, got: &Capture) -> Result<(), RuleViolation> {
        for want in &self.nodes {
            let (node, in_tree) = find(got, &want.key)
                .ok_or_else(|| RuleViolation::new(format!("node {:?} is missing", want.key)))?;
            if in_tree == want.outside_tree {
                let is = if in_tree { "is" } else { "is not" };
                return Err(RuleViolation::new(format!(
                    "node {:?} {is} in the accessibility tree",
                    want.key
                )));
            }
            let node = &node;
            let role = field(node, "role").unwrap_or_default();
            if role != want.role {
                return Err(RuleViolation::new(format!(
                    "node {:?}: role {role:?}, expected {:?}",
                    want.key, want.role
                )));
            }
            if let Some(label) = &want.label {
                let name = field(node, "name");
                if name != Some(label.as_str()) {
                    return Err(RuleViolation::new(format!(
                        "node {:?}: label {name:?}, expected {label:?}",
                        want.key
                    )));
                }
            }
            for (&flag, &on) in &want.states {
                if flag.on(node, &got.busy) != on {
                    let word = flag.word();
                    let is = if on { "is not" } else { "is" };
                    return Err(RuleViolation::new(format!(
                        "node {:?} {is} {word}",
                        want.key
                    )));
                }
            }
        }
        if got.focus != self.focus {
            return Err(RuleViolation::new(format!(
                "focus order {:?}, expected {:?}",
                got.focus, self.focus
            )));
        }
        for rule in &self.layout {
            rule.check(got)?;
        }
        crate::native::check(got)
    }
}
