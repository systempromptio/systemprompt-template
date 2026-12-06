//! What the host heard back, taken into the section: a folder's entries, a
//! change kept or refused with its reason, the open document's parts, and
//! who reaches the document being shared.

use super::super::model::{Crumb, Entry, Listing};
use super::super::port::{DriveAnswer, DriveAsked, DrivePort};
use super::super::problem::{DriveNotice, DriveNoticeTitle, DriveProblem};
use super::super::sharing::Sharing;
use super::super::state::{DriveBody, DriveSheet, DriveState, Ticket};
use super::{reader, reread, share, threads, uploads};
use crate::row::RowRef;

const fn notify(s: &mut DriveState, title: DriveNoticeTitle, problem: DriveProblem) {
    s.notice = Some(DriveNotice { title, problem });
}

// Why: a row read again takes the place of the one held, so a page over
// rows already shown never draws one twice.
fn extend(held: &mut Vec<Entry>, entries: Vec<Entry>) {
    for entry in entries {
        match held.iter_mut().find(|e| e.id == entry.id) {
            Some(slot) => *slot = entry,
            None => held.push(entry),
        }
    }
}

// Why: a first page replaces the list and lets go of every change the host
// kept (the read shows it now); a later page extends it. A first page read
// again over rows paged in after it keeps those rows drawn below it until
// they are paged again, so a refresh never takes rows away from under the
// person; a row absent from the first page is let go.
fn listed(s: &mut DriveState, listing: Listing, extends: bool) {
    s.failed = None;
    s.more = listing.more;
    s.loading_more = false;
    match (&mut s.entries, extends) {
        (Some(held), true) => extend(held, listing.entries),
        (held, false) => {
            let paged = held.take().filter(|_| listing.more).unwrap_or_default();
            let mut entries = listing.entries;
            let tail: Vec<Entry> = paged.into_iter().skip(entries.len()).collect();
            extend(&mut entries, tail);
            s.entries = Some(entries);
            s.optimism.retain(|change| !change.settled);
        },
        (None, true) => s.entries = Some(listing.entries),
    }
    if let Some(picked) = s.selected.take() {
        let kept = picked.into_iter().filter(|id| s.entry(id).is_some());
        s.selected = Some(kept.collect());
    }
}

// Why: a folder made shows in the list at once, so its name can be given
// where it stands before the read answers; a document made is opened.
fn made(s: &mut DriveState, entry: Entry) {
    if !entry.is_folder() {
        return;
    }
    if let Some(held) = s.entries.as_mut()
        && !held.iter().any(|e| e.id == entry.id)
    {
        held.push(entry);
    }
}

fn kept<P: DrivePort>(port: &mut P, ticket: Ticket) {
    let s = port.drive();
    for change in &mut s.optimism {
        if change.ticket == ticket {
            change.settled = true;
        }
    }
    reread(port);
}

// Why: a change the host refused is put back, with its reason; what was to
// be undone is forgotten with it.
fn edit_refused<P: DrivePort>(port: &mut P, ticket: Ticket, problem: DriveProblem) {
    let s = port.drive();
    let back: Vec<RowRef> = s
        .optimism
        .iter()
        .filter(|change| change.ticket == ticket)
        .map(|change| change.id.clone())
        .collect();
    s.optimism.retain(|change| change.ticket != ticket);
    if let Some(trashed) = &mut s.trashed {
        trashed.ids.retain(|id| !back.contains(id));
        if trashed.ids.is_empty() {
            s.trashed = None;
        }
    }
    notify(s, DriveNoticeTitle::Changed, problem);
}

fn refused<P: DrivePort>(port: &mut P, asked: &DriveAsked, problem: DriveProblem) {
    let s = port.drive();
    match asked {
        DriveAsked::Read => s.failed = Some(problem),
        DriveAsked::More => {
            s.loading_more = false;
            notify(s, DriveNoticeTitle::Opened, problem);
        },
        DriveAsked::Folders => {
            if let DriveSheet::Move(picker) = &mut s.sheet {
                picker.failed = Some(problem);
            }
        },
        DriveAsked::Edit(ticket) => edit_refused(port, *ticket, problem),
        DriveAsked::Upload(ticket) => uploads::refused(s, *ticket, problem),
        DriveAsked::UploadCancel(ticket) => uploads::cancel_refused(s, *ticket, problem),
        DriveAsked::Download => notify(s, DriveNoticeTitle::Downloaded, problem),
        DriveAsked::Open | DriveAsked::Body => {
            if let Some(reader) = s.reader.as_mut()
                && (*asked == DriveAsked::Body || reader.body == DriveBody::Loading)
            {
                reader.body = DriveBody::Failed(problem);
            }
        },
        DriveAsked::Comment | DriveAsked::Reply | DriveAsked::Settle => {
            threads::refused(port, *asked, problem);
        },
        DriveAsked::Revisions => {
            if let Some(reader) = s.reader.as_mut() {
                reader.revisions_failed = Some(problem);
            }
        },
        DriveAsked::RestoreRevision => notify(s, DriveNoticeTitle::Restored, problem),
        DriveAsked::Access | DriveAsked::Share | DriveAsked::CopyText => match &mut s.sheet {
            DriveSheet::Share(share) => {
                share.working = false;
                share.failed = Some(problem);
            },
            _ => notify(s, DriveNoticeTitle::Shared, problem),
        },
        DriveAsked::People => {
            if let DriveSheet::Share(share) = &mut s.sheet {
                share.found.clear();
            }
        },
    }
}

// Why: an answer about a document counts only while that document is open.
fn reading<'a>(s: &'a mut DriveState, id: &RowRef) -> Option<&'a mut super::super::state::Reader> {
    s.reader.as_mut().filter(|reader| &reader.id == id)
}

fn picked_folders(s: &mut DriveState, parent: Option<&RowRef>, folders: Vec<Crumb>) {
    if let DriveSheet::Move(picker) = &mut s.sheet
        && picker.trail.last().map(|crumb| &crumb.id) == parent
    {
        picker.folders = Some(folders);
    }
}

fn held_access(s: &mut DriveState, id: &RowRef, sharing: Sharing) {
    if let DriveSheet::Share(share) = &mut s.sheet
        && share.document == *id
    {
        share.held = Some(sharing);
        share.failed = None;
    }
}

// Why: one answer taken in: the section moves, and what follows from it
// (the folder read again, the access listed again) goes to the host.
pub fn answer<P: DrivePort>(port: &mut P, answer: DriveAnswer) {
    let s = port.drive();
    match answer {
        DriveAnswer::Listed { listing, extends } => listed(s, listing, extends),
        DriveAnswer::Folders { parent, folders } => picked_folders(s, parent.as_ref(), folders),
        DriveAnswer::Kept(ticket) => kept(port, ticket),
        DriveAnswer::Created { ticket, entry } => {
            made(s, *entry);
            kept(port, ticket);
        },
        DriveAnswer::Uploading {
            ticket,
            name,
            total,
        } => uploads::sending(s, ticket, name, total),
        DriveAnswer::UploadProgress {
            ticket,
            sent,
            total,
        } => uploads::progress(s, ticket, sent, total),
        DriveAnswer::Uploaded { ticket, entry } => uploads::landed(port, ticket, entry.is_some()),
        DriveAnswer::Opened(opened) => {
            if let Some(reader) = reading(s, &opened.id) {
                reader.name.clone_from(&opened.name);
                reader.opened = Some(*opened);
            }
        },
        DriveAnswer::Body { id, body } => {
            if let Some(reader) = reading(s, &id) {
                reader.body = body;
            }
        },
        DriveAnswer::Comments { id, comments } => {
            if let Some(reader) = reading(s, &id) {
                reader.comments = Some(comments);
                reader.settling.clear();
            }
        },
        DriveAnswer::Commented => threads::commented(port),
        DriveAnswer::Replied => threads::replied(port),
        DriveAnswer::Presence { id, editors } => {
            if let Some(reader) = reading(s, &id) {
                reader.editors = editors;
            }
        },
        DriveAnswer::Revisions { id, revisions } => {
            if let Some(reader) = reading(s, &id) {
                reader.revisions = Some(revisions);
            }
        },
        DriveAnswer::RevisionRestored { id, proposed } => {
            if let Some(reader) = reading(s, &id) {
                reader.revisions = None;
                reader.restore_proposed = proposed;
                reader::reread(port);
            }
        },
        DriveAnswer::Access { id, sharing } => held_access(s, &id, *sharing),
        DriveAnswer::People { query, found } => {
            if let DriveSheet::Share(share) = &mut s.sheet
                && share.query == query
            {
                share.found = found;
            }
        },
        DriveAnswer::Shared => share::changed(port, None),
        DriveAnswer::LinkMade(address) => share::changed(port, Some(address)),
        DriveAnswer::Refused { asked, problem } => refused(port, &asked, problem),
    }
}
