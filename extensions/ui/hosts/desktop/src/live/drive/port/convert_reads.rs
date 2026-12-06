//! A read's answers taken into the section: its documents and its folders
//! arrive apart and are joined into one listing once both are held (dropped
//! when a later read superseded it), and a folder picker's folders go to
//! the sheet that asked for them.

use systemprompt_identifiers::DocumentFolderId;
use systemprompt_models::documents::client::{DriveFolder, DriveListing};
use systemprompt_ui_sections::drive::model::{Crumb, Entry, Listing};
use systemprompt_ui_sections::drive::{DriveAnswer as Answer, DriveAsked, answer};

use super::entries::{document, folder};
use super::{problem, refuse, row, session};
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

pub(super) fn listed(
    app: &mut LiveApp,
    generation: u64,
    result: &Result<DriveListing, DriveProblem>,
) {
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
            let asked = if extends {
                DriveAsked::More
            } else {
                DriveAsked::Read
            };
            refuse(app, asked, problem(*fault));
        },
    }
}

pub(super) fn subfolders(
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
        .is_some_and(|p| p.parent.as_ref() == parent)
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
            (None, Err(fault)) => refuse(app, DriveAsked::Folders, problem(*fault)),
            (None, Ok(_)) => {},
        }
    }
}
