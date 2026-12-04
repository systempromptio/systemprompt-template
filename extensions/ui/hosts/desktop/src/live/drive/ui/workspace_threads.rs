//! The open document's threads, details and history as the workspace draws
//! them, each read from the Drive section's reader: a thread anchored to the
//! paragraph its node names, a reply or a settle in flight, the facts the
//! drawer lists and the revisions History offers.

use chrono::{DateTime, Local, Utc};
use systemprompt_harness::client::screen::drive::AnchorChoice;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_sections::drive::model::{Comment, CommentFilter as Filter};
use systemprompt_ui_sections::drive::{DriveSay, Reader};
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::drive::workspace::{CommentFilter, DocThread, DocThreads, ThreadAnchor};
use systemprompt_ui_views::drive::{CommentLine, RevisionLine, ThreadAct, When};
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::LiveApp;

fn when(at: Option<DateTime<Utc>>, now: DateTime<Utc>) -> When {
    at.map_or_else(
        || When {
            ago_ms: 0,
            absolute: String::new(),
        },
        |at| When {
            ago_ms: (now - at).num_milliseconds(),
            absolute: at
                .with_timezone(&Local)
                .format("%e %b %Y, %H:%M")
                .to_string(),
        },
    )
}

fn line(comment: &Comment, now: DateTime<Utc>) -> CommentLine {
    CommentLine {
        id: RowRef(comment.id.0.clone()),
        author: comment.author.clone(),
        body: comment.body.clone(),
        when: when(comment.at, now),
    }
}

// Why: an anchor names a node as the read's lines do, bare or with the
// line's hash after a colon.
fn names(mark: &AnchorChoice, node: &str) -> bool {
    !mark.node.is_empty()
        && (mark.node == node
            || node
                .rsplit_once(':')
                .is_some_and(|(bare, _)| bare == mark.node))
}

// Why: the last preview read may predate the node a fresh comment names, so
// the live editor's blocks answer an anchor the preview does not hold.
pub(crate) fn anchor(
    comment: &Comment,
    marks: &[AnchorChoice],
    live: &[AnchorChoice],
) -> Option<ThreadAnchor> {
    let node = comment.anchor.as_ref()?;
    let found = [marks, live].into_iter().find_map(|list| {
        list.iter()
            .position(|m| names(m, node))
            .map(|i| (i, &list[i]))
    });
    Some(ThreadAnchor {
        paragraph: found.map(|(i, _)| i),
        quote: found.map(|(_, m)| m.excerpt.clone()).unwrap_or_default(),
    })
}

// Why: the open document's blocks in the live editor, one per block so a
// place in the list is the block's, each named by its node (empty for a
// block the replica has not named yet).
#[must_use]
pub(super) fn live_marks(app: &LiveApp, id: &DocumentId) -> Vec<AnchorChoice> {
    let edit = &app.drive.ui.edit;
    let Some(source) = edit
        .live
        .as_ref()
        .filter(|l| &l.id == id)
        .and_then(|l| l.source.as_ref())
    else {
        return Vec::new();
    };
    edit.editor
        .doc()
        .blocks()
        .iter()
        .map(|block| {
            let node = source
                .node_of(block.key)
                .map(|n| n.as_str().to_owned())
                .unwrap_or_default();
            let text = block
                .cells
                .first()
                .map(|c| c.text.trim())
                .unwrap_or_default();
            AnchorChoice {
                node,
                excerpt: text.to_owned(),
            }
        })
        .collect()
}

fn opens_with(block: &AnchorChoice, line: &AnchorChoice) -> bool {
    let start = line
        .excerpt
        .trim()
        .trim_end_matches('\u{2026}')
        .trim_end_matches("...")
        .trim_end();
    !start.is_empty() && block.excerpt.starts_with(start)
}

// Why: the live blocks named as the last read named them, where the read's
// line and one block alone open with the same words: a thread whose node the
// replica does not hold still sits beside its paragraph, and never beside a
// paragraph that only shares its number.
#[must_use]
pub(super) fn read_names(read: &[AnchorChoice], live: &[AnchorChoice]) -> Vec<AnchorChoice> {
    live.iter()
        .map(|block| {
            let mut candidates = read.iter().filter(|said| opens_with(block, said));
            let node = match (candidates.next(), candidates.next()) {
                (Some(said), None) if live.iter().filter(|b| opens_with(b, said)).count() == 1 => {
                    said.node.clone()
                },
                _ => String::new(),
            };
            AnchorChoice {
                node,
                excerpt: block.excerpt.clone(),
            }
        })
        .collect()
}

// Why: every thread is handed over; the view lists those the filter asks.
#[must_use]
pub(super) fn threads(
    reader: Option<&Reader>,
    marks: &[AnchorChoice],
    live: &[AnchorChoice],
) -> DocThreads {
    let Some((reader, all)) = reader.and_then(|r| r.comments.as_ref().map(|all| (r, all))) else {
        return DocThreads::Loading;
    };
    let now = Utc::now();
    let list = all
        .iter()
        .filter(|c| c.parent.is_none())
        .map(|root| {
            let replying = reader.replying.as_ref() == Some(&root.id);
            let replies = reader.replies_to(&root.id);
            DocThread {
                id: RowRef(root.id.0.clone()),
                anchor: anchor(root, marks, live),
                comments: std::iter::once(root)
                    .chain(replies)
                    .map(|c| line(c, now))
                    .collect(),
                resolved: root.resolved,
                replying,
                reply: if replying && reader.answering {
                    ThreadAct::Sending
                } else {
                    ThreadAct::Idle
                },
                resolve: if reader.settling.contains(&root.id) {
                    ThreadAct::Sending
                } else {
                    ThreadAct::Idle
                },
            }
        })
        .collect();
    DocThreads::Ready(list)
}

#[must_use]
pub(super) fn filter(reader: Option<&Reader>) -> CommentFilter {
    match reader.map(|r| r.filter) {
        Some(Filter::Resolved) => CommentFilter::Resolved,
        Some(Filter::Open) | None => CommentFilter::Open,
    }
}

#[must_use]
pub(super) fn sending(reader: Option<&Reader>) -> ThreadAct {
    if reader.is_some_and(|r| r.sending) {
        ThreadAct::Sending
    } else {
        ThreadAct::Idle
    }
}

#[must_use]
pub(super) fn revisions(reader: Option<&Reader>) -> Vec<RevisionLine> {
    let now = Utc::now();
    reader
        .and_then(|r| r.revisions.as_ref())
        .map(|all| {
            all.iter()
                .map(|rev| RevisionLine {
                    id: RowRef(rev.id.0.clone()),
                    label: rev.message.clone().unwrap_or_default(),
                    by: rev.author.clone(),
                    when: when(rev.at, now),
                })
                .collect()
        })
        .unwrap_or_default()
}

#[must_use]
pub(super) fn facts(app: &LiveApp, reader: Option<&Reader>) -> Vec<(String, String)> {
    let locale = app.locale;
    let Some(reader) = reader else {
        return Vec::new();
    };
    let mut facts = Vec::new();
    if let Some(opened) = &reader.opened {
        let level = opened.access.words().text(locale).to_owned();
        facts.push((DriveSay::FactAccess.text(locale).to_owned(), level));
        if let Some(path) = &opened.path {
            facts.push((DriveSay::FactFolder.text(locale).to_owned(), path.clone()));
        }
    }
    let modified = app.drive.section.entry(&reader.id).and_then(|e| e.modified);
    if modified.is_some() {
        let at = when(modified, Utc::now()).absolute;
        facts.push((DriveSay::FactUpdated.text(locale).to_owned(), at));
    }
    if let Some(all) = &reader.comments {
        let roots = all.iter().filter(|c| c.parent.is_none());
        let resolved = roots.clone().filter(|c| c.resolved).count();
        let open = roots.count().saturating_sub(resolved);
        let said = DriveSay::CommentsCount.say(
            locale,
            &[
                ("open", &open.to_string()),
                ("resolved", &resolved.to_string()),
            ],
        );
        facts.push((DriveSay::FactComments.text(locale).to_owned(), said));
    }
    facts
}
