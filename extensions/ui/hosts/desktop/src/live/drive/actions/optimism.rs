//! A write shown in the listing before the instance answers it.
//!
//! Put back as it was when the instance refuses it.

use systemprompt_drive::view::DocumentItem;
use systemprompt_identifiers::{DocumentFolderId, DocumentId};

/// One optimistic write, numbered so a superseded answer is told apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct OpTicket(pub u64);

#[derive(Debug, Clone)]
struct Held {
    ticket: OpTicket,
    at: usize,
    prior: DocumentItem,
}

/// The documents changed ahead of the instance, each with how it was.
#[derive(Debug, Clone, Default)]
pub struct Optimism {
    next: u64,
    held: Vec<Held>,
}

impl Optimism {
    fn hold(&mut self, items: &[DocumentItem], id: &DocumentId) -> Option<OpTicket> {
        let at = items.iter().position(|i| &i.id == id)?;
        self.next = self.next.wrapping_add(1);
        let ticket = OpTicket(self.next);
        // Why: a second write before the first answered keeps the document as
        // the instance last had it, and only the latest write's answer counts.
        if let Some(held) = self.held.iter_mut().find(|h| &h.prior.id == id) {
            held.ticket = ticket;
        } else {
            let prior = items.get(at)?.clone();
            self.held.push(Held { ticket, at, prior });
        }
        Some(ticket)
    }

    pub fn rename(
        &mut self,
        items: &mut [DocumentItem],
        id: &DocumentId,
        name: &str,
    ) -> Option<OpTicket> {
        let ticket = self.hold(items, id)?;
        if let Some(item) = items.iter_mut().find(|i| &i.id == id) {
            name.clone_into(&mut item.name);
        }
        Some(ticket)
    }

    // Why: a document moved out of the folder on show leaves the listing.
    pub fn moved(
        &mut self,
        items: &mut Vec<DocumentItem>,
        id: &DocumentId,
        to: Option<&DocumentFolderId>,
        showing: Option<&DocumentFolderId>,
    ) -> Option<OpTicket> {
        let ticket = self.hold(items, id)?;
        if showing.is_some() && to != showing {
            items.retain(|i| &i.id != id);
        } else if let Some(item) = items.iter_mut().find(|i| &i.id == id) {
            item.folder_id = to.cloned();
        }
        Some(ticket)
    }

    pub fn trash(&mut self, items: &mut Vec<DocumentItem>, id: &DocumentId) -> Option<OpTicket> {
        let ticket = self.hold(items, id)?;
        items.retain(|i| &i.id != id);
        Some(ticket)
    }

    #[must_use]
    pub fn pending(&self, id: &DocumentId) -> bool {
        self.held.iter().any(|h| &h.prior.id == id)
    }

    // Why: the answer to the latest write ends the hold; the instance's own
    // copy of the document replaces the guess when it sent one back.
    pub fn settle(
        &mut self,
        items: &mut [DocumentItem],
        ticket: OpTicket,
        id: &DocumentId,
        answer: Option<DocumentItem>,
    ) -> bool {
        let Some(index) = self
            .held
            .iter()
            .position(|h| h.ticket == ticket && &h.prior.id == id)
        else {
            return false;
        };
        self.held.swap_remove(index);
        if let (Some(answer), Some(item)) = (answer, items.iter_mut().find(|i| &i.id == id)) {
            *item = answer;
        }
        true
    }

    // Why: a refused write puts the document back where and as it was.
    pub fn put_back(
        &mut self,
        items: &mut Vec<DocumentItem>,
        ticket: OpTicket,
        id: &DocumentId,
    ) -> bool {
        let Some(index) = self
            .held
            .iter()
            .position(|h| h.ticket == ticket && &h.prior.id == id)
        else {
            return false;
        };
        let held = self.held.swap_remove(index);
        if let Some(item) = items.iter_mut().find(|i| &i.id == id) {
            *item = held.prior;
        } else {
            let at = held.at.min(items.len());
            items.insert(at, held.prior);
        }
        true
    }
}
