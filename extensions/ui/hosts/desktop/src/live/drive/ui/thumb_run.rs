//! The Drive browser's thumbnail asks carried out: the picture kept on disk
//! for this document and revision is read first, and otherwise the Drive is
//! asked within the time an ask is given; a picture it gives is kept on disk
//! for the next start, and what comes back, or none, is told to the window.

use std::sync::Once;

use systemprompt_drive::client::DriveThumbnail;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::client::ThumbnailSize;

use super::super::super::Event;
use super::super::super::runner::ServiceLink;
use super::run::DriveUiEvent;
use crate::platform::thumbs::{ASK_TIMEOUT, DISK_CAP, DiskCache, ThumbKey};

const FOLDER: &str = "drive-thumbs";

static SWEPT: Once = Once::new();

fn image(bytes: Vec<u8>) -> DriveThumbnail {
    DriveThumbnail::Image {
        bytes,
        content_type: None,
        tag: None,
        size: ThumbnailSize::default(),
    }
}

fn from_disk(cache: &DiskCache, key: &ThumbKey) -> Option<DriveThumbnail> {
    SWEPT.call_once(|| cache.sweep());
    cache.read(key).map(image)
}

fn keep(cache: &DiskCache, key: &ThumbKey, thumb: &DriveThumbnail) {
    let DriveThumbnail::Image { bytes, .. } = thumb else {
        return;
    };
    if let Err(error) = cache.keep(key, bytes) {
        tracing::warn!(%error, "a thumbnail was not kept on disk");
    }
}

pub(super) fn run(link: &'static ServiceLink, key: ThumbKey, document: DocumentId) {
    link.runtime.spawn(async move {
        let cache = DiskCache::new(link.services.paths.cache.join(FOLDER), DISK_CAP);
        let (disk, wanted) = (cache.clone(), key.clone());
        let kept = tokio::task::spawn_blocking(move || from_disk(&disk, &wanted))
            .await
            .ok()
            .flatten();
        let answer = if kept.is_some() {
            kept
        } else {
            let asked = async {
                let client = link.services.person.client(&link.services.drive).ok()?;
                client
                    .thumbnail(&document, ThumbnailSize::default(), None)
                    .await
                    .map_err(|error| tracing::warn!(%error, "a thumbnail was not read"))
                    .ok()
            };
            let fetched = tokio::time::timeout(ASK_TIMEOUT, asked)
                .await
                .ok()
                .flatten();
            if let Some(thumb) = fetched.clone() {
                let (disk, at) = (cache, key.clone());
                // Why: discard-ok: the keep is only for the next start; the picture is told to
                // the window either way.
                drop(tokio::task::spawn_blocking(move || {
                    keep(&disk, &at, &thumb);
                }));
            }
            fetched
        };
        link.post(Event::DriveUi(DriveUiEvent::Thumb { key, answer }));
    });
}
