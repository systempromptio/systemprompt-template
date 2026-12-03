//! A knowledge file streamed to disk as it arrives: written slice by slice
//! beside its final name, each slice reported as progress, stopped between
//! slices when the person cancels, and renamed into place only when whole.

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use systemprompt_knowledge_wire::KnowledgeAssetId;
use systemprompt_knowledge_wire::client::{KnowledgeApi, KnowledgeDownloadStream};
use systemprompt_ui_views::components::locale::Catalogue;

use super::super::{Effect, LiveApp};
use super::effect::{KnowledgeEffect, KnowledgeProblem};
use super::events::toast;
use super::words::KnowledgeHostWords as W;

// Why: the most written between two looks at the cancel flag.
pub const SLICE: usize = 64 * 1024;

/// Why a streamed download stopped before the file was kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StreamStop {
    #[error("the download was cancelled")]
    Cancelled,
    #[error("the file could not be written")]
    Unwritable,
    #[error(transparent)]
    Problem(#[from] KnowledgeProblem),
}

/// One download under way, as the page draws it.
#[derive(Debug, Clone)]
pub struct DownloadDesk {
    pub ticket: u64,
    pub name: String,
    pub received: u64,
    pub total: Option<u64>,
    pub cancel: Arc<AtomicBool>,
}

impl DownloadDesk {
    #[must_use]
    pub fn label(&self, locale: systemprompt_ui_views::components::locale::Locale) -> String {
        let received = self.received.to_string();
        self.total.filter(|t| *t > 0).map_or_else(
            || {
                W::DownloadingBytes.say(
                    locale,
                    &[("name", self.name.as_str()), ("received", &received)],
                )
            },
            |total| {
                let percent = (self.received.saturating_mul(100) / total)
                    .min(100)
                    .to_string();
                W::Downloading.say(
                    locale,
                    &[("name", self.name.as_str()), ("percent", &percent)],
                )
            },
        )
    }
}

// Why: the name the instance gave, never a path it could climb out by.
#[must_use]
pub(super) fn kept_path(folder: &Path, name: &str) -> PathBuf {
    let name = Path::new(name)
        .file_name()
        .map_or_else(|| "download".into(), |n| n.to_string_lossy().into_owned());
    folder.join(name)
}

fn part_of(to: &Path) -> PathBuf {
    let mut part = OsString::from(to.as_os_str());
    part.push(".part");
    PathBuf::from(part)
}

fn dropped(part: &Path, stop: StreamStop) -> StreamStop {
    if let Err(error) = std::fs::remove_file(part) {
        tracing::debug!(%error, "a partial knowledge file was not removed");
    }
    stop
}

pub async fn write_stream(
    mut stream: KnowledgeDownloadStream,
    to: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<u64, StreamStop> {
    let part = part_of(to);
    let mut file = std::fs::File::create(&part).map_err(|_unwritable| StreamStop::Unwritable)?;
    let total = stream.size;
    let mut received: u64 = 0;
    while let Some(chunk) = std::future::poll_fn(|cx| stream.body.as_mut().poll_next(cx)).await {
        let chunk = chunk.map_err(|e| dropped(&part, StreamStop::Problem((&e).into())))?;
        for slice in chunk.chunks(SLICE) {
            if cancel.load(Ordering::Acquire) {
                drop(file);
                return Err(dropped(&part, StreamStop::Cancelled));
            }
            file.write_all(slice)
                .map_err(|_unwritable| dropped(&part, StreamStop::Unwritable))?;
            received += slice.len() as u64;
            progress(received, total);
        }
    }
    drop(file);
    if cancel.load(Ordering::Acquire) {
        return Err(dropped(&part, StreamStop::Cancelled));
    }
    std::fs::rename(&part, to).map_err(|_unwritable| dropped(&part, StreamStop::Unwritable))?;
    Ok(received)
}

// Why: the stream asked of the client, then written; a refused ask is the
// instance's reason.
pub async fn stream_into(
    api: &dyn KnowledgeApi,
    asset: &KnowledgeAssetId,
    to: &Path,
    cancel: &AtomicBool,
    progress: impl FnMut(u64, Option<u64>),
) -> Result<u64, StreamStop> {
    let stream = api
        .download_asset_stream(asset)
        .await
        .map_err(|e| StreamStop::Problem((&e).into()))?;
    write_stream(stream, to, cancel, progress).await
}

pub(super) fn start(app: &mut LiveApp, asset: KnowledgeAssetId, name: String) {
    if let Some(held) = app.knowledge.download.take() {
        held.cancel.store(true, Ordering::Release);
    }
    let ticket = app.knowledge.ticket();
    let cancel = Arc::new(AtomicBool::new(false));
    app.knowledge.download = Some(DownloadDesk {
        ticket,
        name: name.clone(),
        received: 0,
        total: None,
        cancel: Arc::clone(&cancel),
    });
    app.push(Effect::Knowledge(KnowledgeEffect::Stream {
        ticket,
        asset,
        name,
        cancel,
    }));
}

pub fn cancel_download(app: &mut LiveApp) {
    if let Some(held) = app.knowledge.download.take() {
        held.cancel.store(true, Ordering::Release);
    }
}

pub(super) fn on_progress(app: &mut LiveApp, ticket: u64, received: u64, total: Option<u64>) {
    if let Some(desk) = app
        .knowledge
        .download
        .as_mut()
        .filter(|d| d.ticket == ticket)
    {
        desk.received = received;
        desk.total = total;
    }
}

pub(super) fn on_streamed(app: &mut LiveApp, ticket: u64, result: &Result<PathBuf, StreamStop>) {
    if app
        .knowledge
        .download
        .as_ref()
        .is_some_and(|d| d.ticket == ticket)
    {
        app.knowledge.download = None;
    }
    match result {
        Ok(_) | Err(StreamStop::Cancelled) => {},
        Err(StreamStop::Problem(problem)) => toast(app, W::NotDownloaded, *problem),
        Err(StreamStop::Unwritable) => {
            let locale = app.locale;
            let spec = systemprompt_ui_views::components::toast::ToastSpec::new(
                systemprompt_ui_views::components::feedback::Tone::Warning,
                W::NotDownloaded.text(locale),
            )
            .description(W::Unwritable.text(locale));
            app.toast_at(spec, None, super::events::now_s());
        },
    }
}
