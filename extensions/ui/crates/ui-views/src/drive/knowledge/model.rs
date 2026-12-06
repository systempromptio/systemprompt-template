//! The Drive listing read as knowledge: a folder is a node, and the
//! documents directly in it are the node's languages, keyed by the language
//! suffix of their names (`guide.en.md`, `guide.es`). A folder is a
//! knowledge folder when it holds such a document or sits under a folder
//! named Knowledge in one of the app's languages, so a new topic shows as an
//! empty node before its first document lands.

use std::collections::{BTreeMap, HashMap, HashSet};

use systemprompt_ui_components::locale::Locale;

use crate::drive::share::ShareLevel;
use crate::transcript::RowRef;

const ROOTS: [&str; 4] = ["knowledge", "conocimiento", "connaissances", "kennis"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedFolder {
    pub id: String,
    pub parent: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedDocument {
    pub id: String,
    pub folder: Option<String>,
    pub name: String,
    pub access: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgeListing {
    pub folders: Vec<ListedFolder>,
    pub documents: Vec<ListedDocument>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeDocument {
    pub id: RowRef,
    pub name: String,
    pub locale: Locale,
    pub access: Option<ShareLevel>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeNode {
    pub id: RowRef,
    pub name: String,
    pub depth: u32,
    pub documents: Vec<NodeDocument>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picked<'a> {
    pub document: &'a NodeDocument,
    pub translated: bool,
}

impl KnowledgeNode {
    #[must_use]
    pub fn languages(&self) -> Vec<Locale> {
        self.documents.iter().map(|d| d.locale).collect()
    }

    #[must_use]
    pub fn pick(&self, wanted: Locale) -> Option<Picked<'_>> {
        let find = |l: Locale| self.documents.iter().find(|d| d.locale == l);
        if let Some(document) = find(wanted) {
            return Some(Picked {
                document,
                translated: true,
            });
        }
        find(Locale::ALL[0])
            .or_else(|| self.documents.first())
            .map(|document| Picked {
                document,
                translated: false,
            })
    }
}

fn tag(segment: &str) -> Option<Locale> {
    Locale::ALL.into_iter().find(|l| l.tag() == segment)
}

#[must_use]
pub fn language_of(name: &str) -> Option<Locale> {
    let lower = name.trim().to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('.').collect();
    if parts.len() < 2 || parts.first().is_none_or(|stem| stem.is_empty()) {
        return None;
    }
    let last = parts.len() - 1;
    tag(parts[last]).or_else(|| (last >= 2).then(|| tag(parts[last - 1])).flatten())
}

#[must_use]
pub fn access_level(word: &str) -> Option<ShareLevel> {
    match word.trim().to_ascii_lowercase().as_str() {
        "view" | "viewer" | "read" | "reader" => Some(ShareLevel::View),
        "comment" | "commenter" => Some(ShareLevel::Comment),
        "edit" | "editor" | "write" | "writer" => Some(ShareLevel::Edit),
        "share" | "manage" | "manager" => Some(ShareLevel::Share),
        "owner" => Some(ShareLevel::Owner),
        _ => None,
    }
}

#[must_use]
pub const fn can_change(level: Option<ShareLevel>) -> bool {
    matches!(level, Some(ShareLevel::Share | ShareLevel::Owner))
}

fn rank(locale: Locale) -> usize {
    Locale::ALL
        .iter()
        .position(|l| *l == locale)
        .unwrap_or(usize::MAX)
}

fn documents(listing: &KnowledgeListing) -> HashMap<&str, Vec<NodeDocument>> {
    let mut by_folder: HashMap<&str, Vec<NodeDocument>> = HashMap::new();
    for doc in &listing.documents {
        let (Some(folder), Some(locale)) = (doc.folder.as_deref(), language_of(&doc.name)) else {
            continue;
        };
        by_folder.entry(folder).or_default().push(NodeDocument {
            id: RowRef(doc.id.clone()),
            name: doc.name.clone(),
            locale,
            access: doc.access.as_deref().and_then(access_level),
        });
    }
    for docs in by_folder.values_mut() {
        docs.sort_by(|a, b| {
            (rank(a.locale), &a.name, &a.id.0).cmp(&(rank(b.locale), &b.name, &b.id.0))
        });
        docs.dedup_by(|b, a| a.locale == b.locale);
    }
    by_folder
}

fn under_root(id: &str, folders: &HashMap<&str, &ListedFolder>) -> bool {
    let mut at = Some(id);
    let mut steps = 0;
    while let Some(here) = at {
        let Some(folder) = folders.get(here) else {
            return false;
        };
        if ROOTS.contains(&folder.name.trim().to_lowercase().as_str()) {
            return true;
        }
        steps += 1;
        if steps > folders.len() {
            return false;
        }
        at = folder.parent.as_deref();
    }
    false
}

fn nearest<'a>(
    folder: &'a ListedFolder,
    folders: &HashMap<&'a str, &'a ListedFolder>,
    kept: &HashSet<&str>,
) -> Option<&'a str> {
    let mut at = folder.parent.as_deref();
    let mut steps = 0;
    while let Some(here) = at {
        if here == folder.id {
            return None;
        }
        if kept.contains(here) {
            return Some(here);
        }
        steps += 1;
        if steps > folders.len() {
            return None;
        }
        at = folders.get(here).and_then(|f| f.parent.as_deref());
    }
    None
}

#[must_use]
pub fn nodes(listing: &KnowledgeListing) -> Vec<KnowledgeNode> {
    let mut docs = documents(listing);
    let folders: HashMap<&str, &ListedFolder> =
        listing.folders.iter().map(|f| (f.id.as_str(), f)).collect();
    let kept: HashSet<&str> = folders
        .keys()
        .copied()
        .filter(|id| docs.contains_key(id) || under_root(id, &folders))
        .collect();
    let mut children: BTreeMap<Option<&str>, Vec<&ListedFolder>> = BTreeMap::new();
    for id in &kept {
        if let Some(folder) = folders.get(id) {
            children
                .entry(nearest(folder, &folders, &kept))
                .or_default()
                .push(folder);
        }
    }
    for list in children.values_mut() {
        list.sort_by(|a, b| (a.name.to_lowercase(), &a.id).cmp(&(b.name.to_lowercase(), &b.id)));
    }
    let mut out = Vec::new();
    let mut stack: Vec<(&ListedFolder, u32)> = children
        .get(&None)
        .map(|l| l.iter().rev().map(|f| (*f, 0)).collect())
        .unwrap_or_default();
    while let Some((folder, depth)) = stack.pop() {
        if out.len() > kept.len() {
            break;
        }
        out.push(KnowledgeNode {
            id: RowRef(folder.id.clone()),
            name: folder.name.clone(),
            depth,
            documents: docs.remove(folder.id.as_str()).unwrap_or_default(),
        });
        if let Some(list) = children.get(&Some(folder.id.as_str())) {
            stack.extend(list.iter().rev().map(|f| (*f, depth + 1)));
        }
    }
    out
}
