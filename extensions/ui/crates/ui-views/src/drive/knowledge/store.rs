//! The knowledge cache the host keeps: the nodes mapped from the last Drive
//! listing (rebuilt only when the listing changes), the node chosen, the
//! bodies already read so a node opened again shows at once, and the folder
//! levels already asked for so each is read once.

use std::collections::{HashMap, HashSet};

use systemprompt_ui_components::locale::Locale;

use super::model::{KnowledgeListing, KnowledgeNode, Picked, nodes};
use super::state::{KnowledgeAccess, KnowledgeBody, KnowledgeOpen, KnowledgePage, KnowledgeRead};
use crate::transcript::RowRef;

#[derive(Debug, Clone, Default)]
pub struct KnowledgeStore {
    listed: Option<KnowledgeListing>,
    nodes: Vec<KnowledgeNode>,
    bodies: HashMap<String, KnowledgeBody>,
    asked: HashSet<String>,
    selected: Option<RowRef>,
}

impl KnowledgeStore {
    pub fn refresh(&mut self, listing: KnowledgeListing) -> bool {
        if self.listed.as_ref() == Some(&listing) {
            return false;
        }
        self.nodes = nodes(&listing);
        let known: HashSet<&str> = self
            .nodes
            .iter()
            .flat_map(|n| n.documents.iter().map(|d| d.id.0.as_str()))
            .collect();
        self.bodies.retain(|id, _| known.contains(id.as_str()));
        if self
            .selected
            .as_ref()
            .is_some_and(|s| !self.nodes.iter().any(|n| n.id == *s))
        {
            self.selected = None;
        }
        self.listed = Some(listing);
        true
    }

    #[must_use]
    pub fn nodes(&self) -> &[KnowledgeNode] {
        &self.nodes
    }

    pub fn select(&mut self, id: &RowRef) -> bool {
        if self.nodes.iter().any(|n| n.id == *id) {
            self.selected = Some(id.clone());
            return true;
        }
        false
    }

    pub fn close(&mut self) {
        self.selected = None;
    }

    #[must_use]
    pub fn node(&self) -> Option<&KnowledgeNode> {
        let at = self.selected.as_ref()?;
        self.nodes.iter().find(|n| n.id == *at)
    }

    #[must_use]
    pub fn open(&self, locale: Locale) -> Option<Picked<'_>> {
        self.node()?.pick(locale)
    }

    fn holds(&self, document: &RowRef) -> bool {
        self.nodes
            .iter()
            .any(|n| n.documents.iter().any(|d| d.id == *document))
    }

    #[must_use]
    pub fn body(&self, document: &RowRef) -> Option<&KnowledgeBody> {
        self.bodies.get(&document.0)
    }

    #[must_use]
    pub fn needs(&self, document: &RowRef) -> bool {
        !matches!(self.body(document), Some(KnowledgeBody::Markdown { .. }))
    }

    pub fn settle(&mut self, document: &RowRef, body: KnowledgeBody) -> bool {
        if !self.holds(document) || body == KnowledgeBody::Loading {
            return false;
        }
        self.bodies.insert(document.0.clone(), body);
        true
    }

    pub fn ask(&mut self, folder: &str) -> bool {
        self.asked.insert(folder.to_owned())
    }

    pub fn forget(&mut self) {
        self.asked.clear();
        self.bodies
            .retain(|_, b| matches!(b, KnowledgeBody::Markdown { .. }));
    }

    #[must_use]
    pub fn page(
        &self,
        read: KnowledgeRead,
        locale: Locale,
        live: Option<(RowRef, KnowledgeBody)>,
    ) -> KnowledgePage {
        let open = self.node().map(|node| {
            let picked = node.pick(locale);
            let document = picked.map(|p| p.document.id.clone());
            let body = document.as_ref().map_or(KnowledgeBody::Loading, |doc| {
                match (self.body(doc), live) {
                    (Some(held @ KnowledgeBody::Markdown { .. }), _) => held.clone(),
                    (_, Some((at, body))) if at == *doc => body,
                    (Some(held), _) => held.clone(),
                    (None, _) => KnowledgeBody::Loading,
                }
            });
            KnowledgeOpen {
                node: node.id.clone(),
                name: node.name.clone(),
                document,
                shown: picked.map_or(locale, |p| p.document.locale),
                translated: picked.is_none_or(|p| p.translated),
                languages: node.languages(),
                body,
                access: KnowledgeAccess {
                    mine: picked.and_then(|p| p.document.access),
                    people: Vec::new(),
                },
            }
        });
        KnowledgePage {
            read,
            nodes: self.nodes.clone(),
            open,
            locale,
        }
    }
}
