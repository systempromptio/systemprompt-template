//! The session list's presses: opening a session, its menu, and a rename,
//! an archive, a restore or a delete drawn at once under a ticket.

use systemprompt_ui_components::theme::rune::TextEdit;

use super::super::intent::ConversationIntent as I;
use super::super::model::SessionKind;
use super::super::port::{ConversationPort, ConversationRequest as R, SessionChange};
use super::super::problem::ConversationCapability;
use super::super::sessions::{Changing, Undo};
use super::super::state::{ConversationState, Feel, Follow};
use super::super::transcript::Transcript;
use super::serves;
use crate::row::RowRef;

fn close_stages(s: &mut ConversationState) {
    s.menu = None;
    s.renaming = None;
    s.rename = TextEdit::default();
    s.deleting = None;
}

fn open<P: ConversationPort>(port: &mut P, row: RowRef) {
    let s = port.conversation();
    close_stages(s);
    s.search = TextEdit::default();
    let Some(found) = s.sessions.row(&row).cloned() else {
        return;
    };
    if found.kind == SessionKind::Chat && !s.is_open(&row) {
        let mut transcript = Transcript::with(found.agent, Some(row.clone()));
        transcript.title = found.title;
        s.open = Some(transcript);
        s.tools_open.clear();
        s.follow = Follow::Latest;
        s.message_menu = None;
        s.selecting = None;
    }
    port.request(R::Open(row));
}

// Why: a change is drawn at once and remembered under its ticket, so a
// refusal puts the list back; a second change to a row waits for the first.
fn change<P: ConversationPort>(port: &mut P, row: RowRef, change: SessionChange) {
    let s = port.conversation();
    close_stages(s);
    if s.sessions.is_changing(&row) {
        return;
    }
    let Some(rows) = s.sessions.rows.as_mut() else {
        return;
    };
    let Some(at) = rows.iter().position(|r| r.id == row) else {
        return;
    };
    let undo = match &change {
        SessionChange::Rename(title) => Undo::Title {
            row: row.clone(),
            was: std::mem::replace(&mut rows[at].title, title.clone()),
        },
        SessionChange::Archive | SessionChange::Restore | SessionChange::Delete => Undo::Row {
            at,
            row: rows.remove(at),
        },
    };
    let ticket = s.ticket();
    s.sessions.changing.push(Changing {
        ticket,
        row: row.clone(),
        undo,
    });
    s.feels.push(Feel::Commit);
    let leaves = !matches!(change, SessionChange::Rename(_)) && s.is_open(&row);
    if let (SessionChange::Rename(title), Some(open)) = (&change, s.open.as_mut())
        && open.conversation.as_ref() == Some(&row)
    {
        open.title.clone_from(title);
    }
    if leaves {
        s.open = None;
        port.request(R::Leave);
    }
    port.request(R::Change {
        ticket,
        row,
        change,
    });
}

fn commit_rename<P: ConversationPort>(port: &mut P) {
    let s = port.conversation();
    let Some(row) = s.renaming.take() else {
        return;
    };
    let title = s.rename.text.trim().to_owned();
    let same = s
        .sessions
        .row(&row)
        .is_none_or(|found| found.title.trim() == title);
    if title.is_empty() || same {
        close_stages(s);
    } else {
        change(port, row, SessionChange::Rename(title));
    }
}

// Why: the menu and the stages it leads to are for conversations (a run
// has its own page), and the menu opens only where the host serves one of
// its changes.
fn stage<P: ConversationPort>(
    port: &mut P,
    row: &RowRef,
    capability: Option<ConversationCapability>,
) -> bool {
    let s = port.conversation();
    let listed = s
        .sessions
        .row(row)
        .is_some_and(|found| found.kind == SessionKind::Chat);
    listed && !s.sessions.is_changing(row) && capability.is_none_or(|c| serves(s, c))
}

pub(super) fn dispatch<P: ConversationPort>(port: &mut P, intent: I) {
    match intent {
        I::Refresh => {
            port.conversation().sessions.read_failed = None;
            port.request(R::ReadSessions);
        },
        I::MoreSessions => {
            if port.conversation().sessions.more {
                port.request(R::MoreSessions);
            }
        },
        I::ShowArchived(archived) => {
            let s = port.conversation();
            if s.sessions.archived != archived && serves(s, ConversationCapability::Archive) {
                close_stages(s);
                s.sessions.archived = archived;
                s.sessions.rows = None;
                port.request(R::ShowArchived(archived));
            }
        },
        I::OpenSession(row) => open(port, row),
        I::OpenMenu(row) => {
            let s = port.conversation();
            let any = [
                ConversationCapability::Rename,
                ConversationCapability::Archive,
                ConversationCapability::Delete,
            ]
            .into_iter()
            .any(|capability| s.can(capability));
            if any && stage(port, &row, None) {
                let s = port.conversation();
                close_stages(s);
                s.menu = Some(row);
                s.feels.push(Feel::Snap);
            }
        },
        I::StartRename(row) => {
            if stage(port, &row, Some(ConversationCapability::Rename)) {
                let s = port.conversation();
                close_stages(s);
                let title = s.sessions.row(&row).map(|r| r.title.clone());
                s.rename = TextEdit::new(title.unwrap_or_default());
                s.renaming = Some(row);
            }
        },
        I::CommitRename => commit_rename(port),
        I::Archive(row) => {
            if stage(port, &row, Some(ConversationCapability::Archive)) {
                change(port, row, SessionChange::Archive);
            }
        },
        I::Restore(row) => {
            if stage(port, &row, Some(ConversationCapability::Archive)) {
                change(port, row, SessionChange::Restore);
            }
        },
        I::AskDelete(row) => {
            if stage(port, &row, Some(ConversationCapability::Delete)) {
                let s = port.conversation();
                close_stages(s);
                s.deleting = Some(row);
            }
        },
        I::ConfirmDelete => {
            if let Some(row) = port.conversation().deleting.take() {
                change(port, row, SessionChange::Delete);
            }
        },
        I::CloseMenu | I::CancelRename | I::CancelDelete => close_stages(port.conversation()),
        _ => {},
    }
}
