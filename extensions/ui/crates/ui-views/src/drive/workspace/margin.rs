//! The comment marks beside the document, one per paragraph (per block
//! while editing) that open threads are anchored to, with how many; a
//! resolved thread draws one only while the filter shows the resolved. The
//! same marks for the read body and the live editor's margin.

use std::collections::BTreeMap;

use systemprompt_ui_components::margin_mark::{MarginMark, mark_key};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::Tx;

use super::model::{CommentFilter, DocThread, WorkspaceDocument};
use super::words::{WorkspaceWords as W, count};
use super::{Send, WorkspaceIntent};
use crate::drive::touch_target;

fn shows(doc: &WorkspaceDocument, th: &DocThread) -> bool {
    !th.resolved || doc.filter == CommentFilter::Resolved
}

/// The threads each marked paragraph holds, in the document's order.
#[must_use]
pub fn margin_threads(doc: &WorkspaceDocument) -> Vec<(usize, Vec<&DocThread>)> {
    if !doc.panes.marks {
        return Vec::new();
    }
    let mut at: BTreeMap<usize, Vec<&DocThread>> = BTreeMap::new();
    for th in doc.threads.list().iter().filter(|th| shows(doc, th)) {
        if let Some(p) = th.paragraph() {
            at.entry(p).or_default().push(th);
        }
    }
    at.into_iter().collect()
}

/// Each marked paragraph's mark, which opens its first thread; marked
/// current while one of its threads is the one selected.
#[must_use]
pub fn margin_marks<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (size, send): (SizeClass, Send<S>),
) -> Vec<(usize, MarginMark<S>)> {
    // Why: a pointer size keeps the mark its own small height, so a marked
    // block is no taller than its words.
    let touch = if size.is_compact() {
        touch_target(t, size)
    } else {
        0.0
    };
    margin_threads(doc)
        .into_iter()
        .filter_map(|(p, here)| {
            let current = doc
                .selected
                .as_ref()
                .is_some_and(|id| here.iter().any(|th| &th.id == id));
            let first = here.first()?.id.clone();
            let label = count(W::MarksHere, doc.locale, here.len());
            let mark = MarginMark::new(
                mark_key(p),
                label,
                here.len(),
                move |state: &mut S, _: &mut Tx| {
                    send(state, WorkspaceIntent::OpenThread(first.clone()));
                },
            )
            .current(current)
            .min_height(touch);
            Some((p, mark))
        })
        .collect()
}
