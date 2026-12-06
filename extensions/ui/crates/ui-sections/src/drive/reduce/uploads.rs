//! Files brought into the Drive: one picked or dropped, each sent with its
//! progress, cancelled or retried, and let go of once settled.

use super::super::port::{DrivePort, DriveRequest};
use super::super::problem::{DriveNotice, DriveNoticeTitle, DriveProblem};
use super::super::shown::{Upload, UploadStage};
use super::super::state::{DriveSheet, DriveState, Ticket};
use super::reread;

pub(super) fn pick<P: DrivePort>(port: &mut P) {
    let s = port.drive();
    s.sheet = DriveSheet::None;
    let parent = s.folder().cloned();
    port.request(DriveRequest::Upload { parent });
}

pub(super) fn dropped<P: DrivePort>(port: &mut P, names: Vec<String>) {
    if names.is_empty() {
        return;
    }
    let parent = port.drive().folder().cloned();
    port.request(DriveRequest::UploadFiles { parent, names });
}

pub(super) fn cancel<P: DrivePort>(port: &mut P, ticket: Ticket) {
    let Some(upload) = port.drive().upload(ticket).filter(|u| !u.is_settled()) else {
        return;
    };
    upload.stage = UploadStage::Cancelled;
    port.request(DriveRequest::CancelUpload(ticket));
}

pub(super) fn retry<P: DrivePort>(port: &mut P, ticket: Ticket) {
    let again =
        |u: &&mut Upload| matches!(u.stage, UploadStage::Failed(_) | UploadStage::Cancelled);
    let Some(upload) = port.drive().upload(ticket).filter(again) else {
        return;
    };
    upload.stage = UploadStage::Sending;
    upload.sent = 0;
    port.request(DriveRequest::RetryUpload(ticket));
}

pub(super) fn dismiss(s: &mut DriveState) {
    s.uploads.retain(|upload| !upload.is_settled());
}

pub(super) fn sending(s: &mut DriveState, ticket: Ticket, name: String, total: u64) {
    if let Some(upload) = s.upload(ticket) {
        upload.name = name;
        upload.sent = 0;
        upload.total = total;
        upload.stage = UploadStage::Sending;
    } else {
        s.uploads.push(Upload {
            ticket,
            name,
            sent: 0,
            total,
            stage: UploadStage::Sending,
        });
    }
}

pub(super) fn progress(s: &mut DriveState, ticket: Ticket, sent: u64, total: u64) {
    if let Some(upload) = s.upload(ticket).filter(|u| !u.is_settled()) {
        upload.sent = sent;
        upload.total = total;
    }
}

pub(super) fn landed<P: DrivePort>(port: &mut P, ticket: Ticket, landed: bool) {
    if let Some(upload) = port.drive().upload(ticket) {
        if landed {
            upload.sent = upload.total;
            upload.stage = UploadStage::Done;
        } else {
            upload.stage = UploadStage::Cancelled;
        }
    }
    if landed {
        reread(port);
    }
}

pub(super) fn refused(s: &mut DriveState, ticket: Option<Ticket>, problem: DriveProblem) {
    if let Some(upload) = ticket.and_then(|ticket| s.upload(ticket)) {
        upload.stage = UploadStage::Failed(problem);
    }
    s.notice = Some(DriveNotice {
        title: DriveNoticeTitle::Uploaded,
        problem,
    });
}

pub(super) fn cancel_refused(s: &mut DriveState, ticket: Ticket, problem: DriveProblem) {
    if let Some(upload) = s
        .upload(ticket)
        .filter(|u| u.stage == UploadStage::Cancelled)
    {
        upload.stage = UploadStage::Sending;
    }
    s.notice = Some(DriveNotice {
        title: DriveNoticeTitle::Changed,
        problem,
    });
}
