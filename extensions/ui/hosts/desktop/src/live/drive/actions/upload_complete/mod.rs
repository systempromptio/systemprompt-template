//! A large upload's last step as the web client takes it: the completion is
//! sent once and never again. After a timeout or a server error the server
//! may still be assembling the file, so the upload is read every two
//! seconds, up to ninety times, while it is open or completing, and its blob
//! is taken from the read; a refusal or a spent wait is a failed upload the
//! row says so of.

use std::future::Future;
use std::time::Duration;

use systemprompt_drive::{DriveClient, DriveError, ImportFile, UploadProgress};
use systemprompt_models::documents::client::{
    DriveCreated, DriveUpload, INLINE_UPLOAD_LIMIT, ImportBlobRequest,
};
use systemprompt_traits::CancellationToken;

const POLL_EVERY: Duration = Duration::from_secs(2);
const POLL_LIMIT: u32 = 90;

// Why: what a read of the upload says of it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Seen {
    Done(String),
    Waiting,
    Refused,
}

// Why: why the wait ended without a blob.
#[derive(Debug)]
enum Spent {
    Refused,
    Waited,
    Cancelled,
    Read(DriveError),
}

// Why: how a large upload ended without a document.
#[derive(Debug)]
pub(super) enum Finish {
    Error(DriveError),
    Unsettled,
}

// Why: open with parts still missing is not assembling: the error that
// sent us here came from a part, and no wait will bring it.
#[must_use]
fn judge(upload: &DriveUpload) -> Seen {
    match upload.status.as_str() {
        "completed" => upload.blob_ref.clone().map_or(Seen::Refused, Seen::Done),
        "open" if !upload.missing_parts.is_empty() => Seen::Refused,
        "open" | "completing" => Seen::Waiting,
        _ => Seen::Refused,
    }
}

// Why: a timeout or a server error leaves the upload possibly assembling; a
// closed upload may be another completion at work. Nothing else is waited
// for.
#[must_use]
fn polls(error: &DriveError) -> bool {
    error.is_transient() || error.error_key() == Some("upload_closed")
}

async fn await_completion<R, F, P, G>(
    mut read: R,
    mut pause: P,
    cancel: &CancellationToken,
) -> Result<String, Spent>
where
    R: FnMut() -> F + Send,
    F: Future<Output = Result<DriveUpload, DriveError>> + Send,
    P: FnMut() -> G + Send,
    G: Future<Output = ()> + Send,
{
    for _ in 0..POLL_LIMIT {
        pause().await;
        if cancel.is_cancelled() {
            return Err(Spent::Cancelled);
        }
        match judge(&read().await.map_err(Spent::Read)?) {
            Seen::Done(blob) => return Ok(blob),
            Seen::Waiting => {},
            Seen::Refused => return Err(Spent::Refused),
        }
    }
    Err(Spent::Waited)
}

async fn poll(
    drive: &DriveClient,
    upload: &DriveUpload,
    cancel: &CancellationToken,
) -> Result<String, Spent> {
    let pause = move || async move {
        tokio::select! {
            () = cancel.cancelled() => {},
            () = tokio::time::sleep(POLL_EVERY) => {},
        }
    };
    let read = move || drive.upload_status(&upload.upload_id);
    await_completion(read, pause, cancel).await
}

pub(super) async fn import(
    drive: &DriveClient,
    file: ImportFile,
    progress: &(dyn Fn(UploadProgress) + Send + Sync),
    cancel: &CancellationToken,
) -> Result<DriveCreated, Finish> {
    if file.bytes.len() <= INLINE_UPLOAD_LIMIT {
        return drive
            .import_file(file, progress, cancel)
            .await
            .map_err(Finish::Error);
    }
    let mime = file
        .mime
        .clone()
        .unwrap_or_else(|| "application/octet-stream".to_owned());
    let opened = drive
        .open_upload(&file.name, &mime, &file.bytes)
        .await
        .map_err(Finish::Error)?;
    let blob = match drive
        .finish_upload(&opened, &file.bytes, progress, cancel)
        .await
    {
        Ok(blob) => blob.blob_ref,
        Err(error) if polls(&error) => match poll(drive, &opened, cancel).await {
            Ok(blob) => blob,
            Err(Spent::Cancelled) => return Err(Finish::Error(DriveError::Cancelled)),
            Err(Spent::Read(error)) => return Err(Finish::Error(error)),
            Err(Spent::Refused | Spent::Waited) => return Err(Finish::Unsettled),
        },
        Err(error) => return Err(Finish::Error(error)),
    };
    let request = ImportBlobRequest {
        blob_ref: blob,
        name: file.name,
        folder_id: file.folder_id,
        message: file.message,
    };
    drive
        .import_blob(&request, file.context_id.as_ref())
        .await
        .map_err(Finish::Error)
}

#[cfg(test)]
mod tests;
