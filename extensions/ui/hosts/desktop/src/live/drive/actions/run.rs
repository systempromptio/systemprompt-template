//! The Drive's client calls as the window's runner carries them out.

use systemprompt_harness::members::drive::DriveHandle;

use super::{DriveAnswer, DriveRequest, DriveUploadJob, call, upload};
use crate::live::Event;
use crate::live::services::Services;

pub(crate) async fn answered(services: &Services, request: DriveRequest) -> Event {
    Event::DriveAction(call(&services.drive, &services.person, request).await)
}

// Why: each chunk's progress is posted to the window as it is sent; the
// returned event settles the upload.
pub(crate) async fn uploaded(
    handle: DriveHandle,
    job: DriveUploadJob,
    post: impl Fn(Event) + Send + Sync,
) -> Event {
    let ticket = job.ticket;
    let progress = |ticket, progress| {
        post(Event::DriveAction(DriveAnswer::UploadProgress {
            ticket,
            progress,
        }));
    };
    let result = upload(&handle, job, &progress).await;
    Event::DriveAction(DriveAnswer::Uploaded { ticket, result })
}
