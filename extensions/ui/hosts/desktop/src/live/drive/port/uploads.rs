//! The section's files in and out on the window: every upload the window
//! starts is taken into the section under a ticket of its own, files dropped
//! on the Drive are held here by path while the section names them, a cancel
//! or a retry reaches the upload it means, and a download is saved where the
//! person chooses.

use std::path::PathBuf;

use systemprompt_identifiers::DocumentFolderId;
use systemprompt_ui_sections::drive::{
    DriveAnswer as Answer, DriveAsked, DriveIntent, Ticket, answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;
use systemprompt_ui_views::components::theme::rune::{El, Tx};

use super::super::actions::{DriveUploadJob, UploadTicket};
use super::super::ui::DriveUiEffect;
use super::{document_id, folder_id, gone, names, refuse, session};
use crate::live::{Effect, LiveApp};
use crate::platform::file_drop::DropFolder;

pub(crate) fn began(app: &mut LiveApp, jobs: &[DriveUploadJob]) {
    for job in jobs {
        let ticket = app.drive.section.ticket();
        session(app).uploads.push((job.ticket, ticket));
        answer(
            app,
            Answer::Uploading {
                ticket,
                name: job.name.clone(),
                total: 0,
            },
        );
    }
}

pub(super) fn section_ticket(app: &mut LiveApp, upload: UploadTicket) -> Option<Ticket> {
    session(app)
        .uploads
        .iter()
        .find(|(held, _)| *held == upload)
        .map(|(_, ticket)| *ticket)
}

fn upload_ticket(app: &mut LiveApp, ticket: Ticket) -> Option<UploadTicket> {
    session(app)
        .uploads
        .iter()
        .find(|(_, held)| *held == ticket)
        .map(|(upload, _)| *upload)
}

fn start(app: &mut LiveApp, jobs: Vec<DriveUploadJob>) {
    for job in jobs {
        app.push(Effect::DriveUpload(job));
    }
}

fn drop_folder(app: &LiveApp) -> DropFolder {
    app.drive.section.trail.last().map_or_else(
        || DropFolder {
            id: String::new(),
            name: String::new(),
        },
        |open| DropFolder {
            id: open.id.0.clone(),
            name: open.name.clone(),
        },
    )
}

pub(crate) fn on_files(app: &mut LiveApp, paths: &[PathBuf]) {
    let target = app
        .platform
        .drop
        .target()
        .cloned()
        .unwrap_or_else(|| drop_folder(app));
    let Some(upload) = app.platform.drop.dropped(Some(&target), paths) else {
        return;
    };
    let named = names(&upload.paths);
    session(app).dropped = Some(upload);
    dispatch(app, DriveIntent::Dropped(named));
}

pub(crate) fn drop_zone(zone: El) -> El {
    zone.on_drop_hover(|app: &mut LiveApp, over: bool, tx: &mut Tx| {
        let folder = drop_folder(app);
        app.platform
            .drop
            .hovered(Some(&folder), over, tx.drag_paths());
    })
    .on_drop_files(|app: &mut LiveApp, files: &[PathBuf], _: &mut Tx| on_files(app, files))
}

pub(super) fn dropped(app: &mut LiveApp, parent: Option<&RowRef>) {
    let Some(upload) = session(app).dropped.take() else {
        return refuse(app, DriveAsked::Upload(None), gone());
    };
    let folder = parent.map_or_else(
        || DocumentFolderId::try_new(upload.folder.id.clone()).ok(),
        folder_id,
    );
    let jobs = app
        .drive
        .actions
        .uploads
        .enqueue(&upload.paths, folder.as_ref(), None);
    began(app, &jobs);
    start(app, jobs);
}

pub(super) fn cancel(app: &mut LiveApp, ticket: Ticket) {
    let stopped =
        upload_ticket(app, ticket).is_some_and(|upload| app.drive.actions.uploads.cancel(upload));
    if !stopped {
        refuse(app, DriveAsked::UploadCancel(ticket), gone());
    }
}

pub(super) fn retry(app: &mut LiveApp, ticket: Ticket) {
    let held = upload_ticket(app, ticket).and_then(|upload| {
        let items = &mut app.drive.actions.uploads.items;
        let at = items.iter().position(|item| item.ticket == upload)?;
        Some(items.remove(at))
    });
    let Some(old) = held else {
        return refuse(app, DriveAsked::Upload(Some(ticket)), gone());
    };
    let jobs = app
        .drive
        .actions
        .uploads
        .enqueue(&[old.path], old.folder.as_ref(), None);
    for job in &jobs {
        session(app).uploads.retain(|(_, held)| *held != ticket);
        session(app).uploads.push((job.ticket, ticket));
        answer(
            app,
            Answer::Uploading {
                ticket,
                name: job.name.clone(),
                total: 0,
            },
        );
    }
    start(app, jobs);
}

pub(super) fn download(app: &mut LiveApp, at: &RowRef) {
    let Some(document) = document_id(at) else {
        return refuse(app, DriveAsked::Download, gone());
    };
    let name = app
        .drive
        .section
        .entry(at)
        .map_or_else(|| at.0.clone(), |entry| entry.name.clone());
    app.push(Effect::DriveUi(DriveUiEffect::Download { document, name }));
}
