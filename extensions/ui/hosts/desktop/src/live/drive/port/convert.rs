//! Each answer the window's Drive actions hear, taken into the section as
//! its own: a read joined from its folders and its documents (dropped when
//! a later read superseded it), a change kept or refused by the ticket the
//! section gave it (a folder made takes its name in its row, a document made
//! opens), the open document, sharing, people and uploads.

use systemprompt_identifiers::DocumentFolderId;
use systemprompt_models::documents::client::{DriveFolder, DriveListing, EditOutcome};
use systemprompt_ui_sections::drive::model::{Access, Crumb, Entry, Listing};
use systemprompt_ui_sections::drive::{
    Asked, DriveAnswer as Answer, DriveIntent, DriveProblem as Problem, Ticket, answer, dispatch,
};

use super::super::actions::{DriveAnswer, UploadFault};
use super::super::ui::open_document;
use super::entries::{document, folder, opened, person};
use super::share::Part;
use super::uploads::section_ticket;
use super::{Waited, document, problem, refuse, row, session, share, waited};
use crate::live::LiveApp;
use crate::live::destinations::drive::DriveProblem;

fn joined(app: &mut LiveApp) {
    let whole = session(app)
        .reading
        .as_ref()
        .is_some_and(|r| r.documents.is_some() && r.folders.is_some());
    if !whole {
        return;
    }
    let Some(read) = session(app).reading.take() else {
        return;
    };
    let (documents, more) = read.documents.unwrap_or_default();
    let mut entries = read.folders.unwrap_or_default();
    entries.extend(documents);
    let listing = Listing { entries, more };
    answer(
        app,
        Answer::Listed {
            listing,
            extends: read.extends,
        },
    );
}

fn listed(app: &mut LiveApp, generation: u64, result: &Result<DriveListing, DriveProblem>) {
    let Some(extends) = session(app)
        .reading
        .as_ref()
        .filter(|r| r.generation == generation)
        .map(|r| r.extends)
    else {
        return;
    };
    match result {
        Ok(listing) => {
            let documents = listing.documents.iter().map(|d| document(app, d)).collect();
            if let Some(read) = session(app).reading.as_mut() {
                read.documents = Some((documents, listing.next_cursor.is_some()));
            }
            joined(app);
        },
        Err(fault) => {
            session(app).reading = None;
            let asked = if extends { Asked::More } else { Asked::Read };
            refuse(app, asked, problem(*fault));
        },
    }
}

fn subfolders(
    app: &mut LiveApp,
    parent: Option<&DocumentFolderId>,
    result: &Result<Vec<DriveFolder>, DriveProblem>,
) {
    let entries: Option<Vec<Entry>> = result
        .as_ref()
        .ok()
        .map(|folders| folders.iter().map(|f| folder(app, f)).collect());
    let reads = session(app)
        .reading
        .as_ref()
        .is_some_and(|r| r.folders.is_none() && r.folder.as_ref() == parent);
    if reads {
        if let Some(read) = session(app).reading.as_mut() {
            read.folders = Some(entries.clone().unwrap_or_default());
        }
        joined(app);
    }
    if session(app)
        .picking
        .as_ref()
        .is_some_and(|p| p.as_ref() == parent)
    {
        session(app).picking = None;
        match (&entries, result) {
            (Some(entries), _) => {
                let folders = entries
                    .iter()
                    .map(|e| Crumb {
                        id: e.id.clone(),
                        name: e.name.clone(),
                    })
                    .collect();
                let parent = parent.map(row);
                answer(app, Answer::Folders { parent, folders });
            },
            (None, Err(fault)) => refuse(app, Asked::Folders, problem(*fault)),
            (None, Ok(_)) => {},
        }
    }
}

fn settle<T>(
    app: &mut LiveApp,
    on: &Waited,
    result: Result<T, DriveProblem>,
    kept: impl FnOnce(&mut LiveApp, Ticket, T),
) {
    let Some(Some(ticket)) = waited(app, on) else {
        return;
    };
    match result {
        Ok(value) => kept(app, ticket, value),
        Err(fault) => refuse(app, Asked::Edit(ticket), problem(fault)),
    }
}

fn kept<T>(app: &mut LiveApp, ticket: Ticket, _: T) {
    answer(app, Answer::Kept(ticket));
}

fn created(app: &mut LiveApp, ticket: Ticket, entry: Entry) {
    answer(
        app,
        Answer::Created {
            ticket,
            entry: Box::new(entry),
        },
    );
}

fn quiet(app: &mut LiveApp, on: &Waited, asked: Asked, result: Result<Answer, DriveProblem>) {
    if waited(app, on).is_none() {
        return;
    }
    match result {
        Ok(heard) => answer(app, heard),
        Err(fault) => refuse(app, asked, problem(fault)),
    }
}

fn link_address(app: &LiveApp, path: &str) -> String {
    app.accounts.active_account().map_or_else(
        || path.to_owned(),
        |account| format!("{}{path}", account.url.trim_end_matches('/')),
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "one match over every answer the section takes, read top to bottom"
)]
pub(crate) fn heard(app: &mut LiveApp, heard: &DriveAnswer) {
    match heard.clone() {
        DriveAnswer::Listed { generation, result }
        | DriveAnswer::Searched { generation, result } => listed(app, generation, &result),
        DriveAnswer::Subfolders { parent, result } => subfolders(app, parent.as_ref(), &result),
        DriveAnswer::FolderCreated { result } => {
            settle(app, &Waited::NewFolder, result, |app, ticket, f| {
                let mut entry = folder(app, &f);
                entry.access = Access::Own;
                let id = entry.id.clone();
                created(app, ticket, entry);
                dispatch(app, DriveIntent::AskRename(id));
            })
        },
        DriveAnswer::DocumentCreated { result } => {
            settle(app, &Waited::NewDocument, result, |app, ticket, made| {
                let entry = document(app, &made.document);
                let (id, name) = (entry.id.0.clone(), entry.name.clone());
                created(app, ticket, entry);
                open_document(app, &id, &name);
            })
        },
        DriveAnswer::Copied { id, result } => {
            settle(app, &Waited::Copy(id), result, |app, ticket, made| {
                let entry = document(app, &made.document);
                created(app, ticket, entry);
            })
        },
        DriveAnswer::Renamed { ticket, result, .. } | DriveAnswer::Moved { ticket, result, .. } => {
            settle(app, &Waited::Op(ticket), result, kept);
        },
        DriveAnswer::Trashed { ticket, result, .. } => {
            settle(app, &Waited::Op(ticket), result, kept)
        },
        DriveAnswer::FolderRenamed { id, result } | DriveAnswer::FolderMoved { id, result } => {
            settle(app, &Waited::Folder(id), result, kept);
        },
        DriveAnswer::Untrashed { id, result } => settle(app, &Waited::Untrash(id), result, kept),
        DriveAnswer::Opened { id, result } => {
            let open = app
                .drive
                .section
                .reader
                .as_ref()
                .is_some_and(|r| r.id == row(&id));
            match result {
                Ok(detail) => answer(app, Answer::Opened(Box::new(opened(&detail)))),
                Err(fault) if open => refuse(app, Asked::Open, problem(fault)),
                Err(_) => {},
            }
        },
        DriveAnswer::Commented { id, result } => quiet(
            app,
            &Waited::Comment(id),
            Asked::Comment,
            result.map(|_| Answer::Commented),
        ),
        DriveAnswer::Resolved { ticket, result, .. }
        | DriveAnswer::Reopened { ticket, result, .. } => {
            if waited(app, &Waited::Settle(ticket)).is_some()
                && let Err(fault) = result
            {
                refuse(app, Asked::Settle, problem(fault));
            }
        },
        DriveAnswer::Restored { id, result } => {
            let at = row(&id);
            let restored = result.map(|outcome| Answer::RevisionRestored {
                id: at,
                proposed: matches!(*outcome, EditOutcome::Proposed(_)),
            });
            quiet(app, &Waited::Restore(id), Asked::RestoreRevision, restored);
        },
        DriveAnswer::Shared { id, result }
        | DriveAnswer::Revoked { id, result, .. }
        | DriveAnswer::LinkRevoked { id, result, .. }
        | DriveAnswer::InviteRevoked { id, result, .. } => {
            quiet(
                app,
                &Waited::Share(id),
                Asked::Share,
                result.map(|()| Answer::Shared),
            );
        },
        DriveAnswer::InviteMade { id, result } => {
            quiet(
                app,
                &Waited::Share(id),
                Asked::Share,
                result.map(|_| Answer::Shared),
            );
        },
        DriveAnswer::Transferred { id, result } => {
            quiet(
                app,
                &Waited::Share(id),
                Asked::Share,
                result.map(|_| Answer::Shared),
            );
        },
        DriveAnswer::LinkMade { id, result } => {
            let made = result.map(|made| Answer::LinkMade(link_address(app, &made.path)));
            quiet(app, &Waited::Share(id), Asked::Share, made);
        },
        DriveAnswer::Grants { id, result } => share::heard(app, &id, result.map(Part::Grants)),
        DriveAnswer::PublicLinks { id, result } => share::heard(app, &id, result.map(Part::Links)),
        DriveAnswer::Invites { id, result } => share::heard(app, &id, result.map(Part::Invites)),
        DriveAnswer::PeopleFound { query, result } => match result {
            Ok(found) => {
                let found = found.iter().map(person).collect();
                answer(app, Answer::People { query, found });
            },
            Err(fault) => refuse(app, Asked::People, problem(fault)),
        },
        DriveAnswer::UploadProgress { ticket, progress } => {
            if let Some(ticket) = section_ticket(app, ticket) {
                let (sent, total) = (progress.sent_bytes, progress.total_bytes);
                answer(
                    app,
                    Answer::UploadProgress {
                        ticket,
                        sent,
                        total,
                    },
                );
            }
        },
        DriveAnswer::Uploaded { ticket, result } => {
            let Some(ticket) = section_ticket(app, ticket) else {
                return;
            };
            match result {
                Ok(made) => {
                    let entry = Some(Box::new(document(app, &made.document)));
                    answer(app, Answer::Uploaded { ticket, entry });
                },
                Err(UploadFault::Cancelled) => answer(
                    app,
                    Answer::Uploaded {
                        ticket,
                        entry: None,
                    },
                ),
                Err(UploadFault::Unreadable) => {
                    refuse(app, Asked::Upload(Some(ticket)), Problem::FileUnread)
                },
                Err(UploadFault::Problem(fault)) => {
                    refuse(app, Asked::Upload(Some(ticket)), problem(fault));
                },
            }
        },
        DriveAnswer::Comments {
            id,
            result: Ok(all),
        } => {
            let comments = all.iter().map(document::comment).collect();
            answer(
                app,
                Answer::Comments {
                    id: row(&id),
                    comments,
                },
            );
        },
        DriveAnswer::Replied { id, result } => quiet(
            app,
            &Waited::Reply(id),
            Asked::Reply,
            result.map(|_| Answer::Replied),
        ),
        DriveAnswer::OwnersNamed { .. }
        | DriveAnswer::People { .. }
        | DriveAnswer::Comments { .. }
        | DriveAnswer::Thumbnail { .. } => {},
    }
}
