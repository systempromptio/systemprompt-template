//! How the knowledge base takes what its host heard back: a reading into
//! its place, a change into the tree and the open page, and a refusal as
//! the failure of what was asked.

use super::super::model::Reply;
use super::super::port::{Asked, KnowledgeAnswer, KnowledgePort, KnowledgeRequest, Wrote};
use super::super::problem::KnowledgeProblem;
use super::super::state::{Answering, KnowledgeLoad, KnowledgeNotice, KnowledgeState};
use super::{close, open};
use crate::row::RowRef;

fn wrote<P: KnowledgePort>(port: &mut P, wrote: Wrote) {
    let s = port.knowledge();
    s.writing = None;
    s.over = None;
    match wrote {
        Wrote::Created(page) => {
            s.notice = Some(KnowledgeNotice::Created);
            let id = page.id.clone();
            open(port, id, Some(*page));
            port.request(KnowledgeRequest::Tree);
        },
        Wrote::Saved(page) => {
            s.notice = Some(KnowledgeNotice::Saved);
            for node in s.spaces.iter_mut().flat_map(|space| &mut space.nodes) {
                if node.id == page.id {
                    node.title.clone_from(&page.title);
                }
            }
            if let Some(open) = s.opened.as_mut().filter(|open| open.id == page.id) {
                open.page = Some(*page);
            }
        },
        // Why: a binned page leaves the tree at once, with the pages under
        // it, and has no page left to show.
        Wrote::Binned(id) => {
            s.notice = Some(KnowledgeNotice::Binned);
            s.trail.retain(|at| at != &id);
            for space in &mut s.spaces {
                space.nodes.retain(|node| node.id != id);
            }
            if s.opened.as_ref().is_some_and(|open| open.id == id) {
                close(port);
            }
        },
    }
}

// Why: a failed reading says why in its own place; a refused change is said
// once and what it was sent from stays, to be sent again.
fn refused(s: &mut KnowledgeState, asked: Asked, problem: KnowledgeProblem) {
    let failed = KnowledgeLoad::Failed(problem);
    match asked {
        Asked::Tree => s.load = failed,
        Asked::Read => {
            if let Some(open) = s.opened.as_mut() {
                open.load = failed;
            }
        },
        Asked::Search => s.searched = failed,
        Asked::Ask => s.answer = Answering::Failed(problem),
        Asked::Create | Asked::Save | Asked::Bin => {
            s.writing = None;
            s.notice = Some(KnowledgeNotice::Refused(problem));
        },
    }
}

pub fn answer<P: KnowledgePort>(port: &mut P, answer: KnowledgeAnswer) {
    let s = port.knowledge();
    match answer {
        KnowledgeAnswer::Tree(spaces) => {
            s.spaces = spaces;
            let held = |id: &RowRef| {
                s.spaces
                    .iter()
                    .any(|space| &space.id == id || space.nodes.iter().any(|n| &n.id == id))
            };
            let kept = s.trail.iter().take_while(|id| held(id)).count();
            s.trail.truncate(kept);
            s.load = KnowledgeLoad::Ready;
        },
        // Why: an answer for a page that is not the open one is dropped.
        KnowledgeAnswer::Read(page) => {
            if let Some(open) = s.opened.as_mut().filter(|open| open.id == page.id) {
                open.page = Some(*page);
                open.load = KnowledgeLoad::Ready;
            }
        },
        KnowledgeAnswer::Found { hits, text_only } => {
            s.hits = hits;
            s.text_only = text_only;
            s.searched = KnowledgeLoad::Ready;
        },
        KnowledgeAnswer::Answered(reply) => {
            s.answer = match reply {
                Reply::Answered { text, sources } => Answering::Answered { text, sources },
                Reply::NotFound => Answering::NotFound,
            };
        },
        KnowledgeAnswer::Wrote(done) => wrote(port, done),
        KnowledgeAnswer::Refused { asked, problem } => refused(s, asked, problem),
    }
}
