//! Files on the draft: chosen in the system's file dialog (Mod+U),
//!
//! a copied image pasted into the draft, or files dropped anywhere on the
//! window, which glows the composer's edge while the drag is over it.
//!
//! Each file is read off the UI thread for its kind and size and joins the
//! draft as the engine takes it, a path it reads when the message is sent. A
//! file the engine or the model cannot take stays on the draft with the reason
//! in one line and is never sent: a folder, an unreadable file, one over the
//! engine's attachment limit, an image for a model that reads none.

use std::path::{Path, PathBuf};

use rune::FileDialogOptions;
use systemprompt_engine::tools::ReadLimits;
use systemprompt_models::session::run::{AttachmentInput, CommandInfo};
use systemprompt_ui_views::components::theme::rune::{El, Tx};
use systemprompt_ui_views::composer::{
    AttachmentDetail, AttachmentKind, ComposerExtras, Refusal, attachment_name, attachment_size,
};

use super::error::LiveError;
use super::offers::project_files;
use super::runner::{ServiceLink, settle};
use super::{Effect, Event, LiveApp};

const CHOOSE_FILES: &str = "Attach files";
const DIALOG: &str = "Files";
const NOT_A_FILE: &str = "A folder cannot be attached";
const PASTED: &str = "pasted";

#[derive(Debug, Clone)]
pub enum ComposerEffect {
    Choose,
    Paste,
    Save(Vec<u8>),
    Check(Vec<PathBuf>),
    Commands(PathBuf),
    Files(PathBuf),
}

/// A file read for the draft: where it is and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedFile {
    pub path: PathBuf,
    pub detail: AttachmentDetail,
}

#[derive(Debug, Clone)]
pub enum ComposerEvent {
    // Why: the dialog's answer, or a pasted image saved as a file.
    Chosen(Result<Option<Vec<PathBuf>>, LiveError>),
    Checked(Vec<Result<CheckedFile, Refusal>>),
    Commands(Result<Vec<CommandInfo>, LiveError>),
    Files(Result<Vec<PathBuf>, LiveError>),
}

// Why: the engine's own limit on a file it is handed whole.
#[must_use]
pub fn attachment_limit() -> u64 {
    u64::try_from(ReadLimits::default().max_attachment_bytes).unwrap_or(u64::MAX)
}

// Why: the kind as the engine reads it (its `mime_for`): images and PDFs go
// as data, anything else as text.
#[must_use]
pub fn attachment_kind(path: &Path) -> AttachmentKind {
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" => AttachmentKind::Image,
        "pdf" => AttachmentKind::Pdf,
        _ => AttachmentKind::Text,
    }
}

fn file_name_of(path: &Path) -> String {
    attachment_name(&AttachmentInput::Path(path.to_path_buf()))
}

// Why: blocking; a stat per file, run on the blocking pool.
pub fn check_attachment(path: PathBuf) -> Result<CheckedFile, Refusal> {
    let refuse = |cause: String| Refusal {
        name: file_name_of(&path),
        cause,
    };
    let meta = match std::fs::metadata(&path) {
        Ok(meta) => meta,
        Err(unreadable) => return Err(refuse(unreadable.to_string())),
    };
    if !meta.is_file() {
        return Err(refuse(NOT_A_FILE.to_owned()));
    }
    if meta.len() > attachment_limit() {
        return Err(refuse(format!(
            "Over the {} attachment limit",
            attachment_size(attachment_limit())
        )));
    }
    let detail = AttachmentDetail {
        kind: attachment_kind(&path),
        bytes: meta.len(),
    };
    Ok(CheckedFile { path, detail })
}

fn save_pasted(dir: &Path, png: &[u8]) -> Result<Option<Vec<PathBuf>>, LiveError> {
    let path = dir.join(format!("{PASTED}-{}.png", uuid::Uuid::new_v4().simple()));
    std::fs::write(&path, png)?;
    Ok(Some(vec![path]))
}

async fn off_thread<T: Send + 'static>(
    job: impl FnOnce() -> Result<T, LiveError> + Send + 'static,
) -> Result<T, LiveError> {
    tokio::task::spawn_blocking(job).await?
}

fn answer_with(
    link: &'static ServiceLink,
    job: impl Future<Output = ComposerEvent> + Send + 'static,
) {
    link.spawn_task(
        "composer",
        async move { link.post(Event::Composer(job.await)) },
    );
}

pub fn run(link: &'static ServiceLink, effect: ComposerEffect) {
    let s = &link.services;
    match effect {
        // Why: a dialog and a clipboard read are asked for through the
        // window's own `Tx`, and their answers come back as events.
        ComposerEffect::Choose => link.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
            let options = FileDialogOptions {
                title: CHOOSE_FILES.to_owned(),
                ..FileDialogOptions::default()
            };
            tx.open_files(options, |app: &mut LiveApp, result, _: &mut Tx| {
                let chosen = result.map_err(LiveError::from);
                app.on(Event::Composer(ComposerEvent::Chosen(chosen)));
                settle(app);
            });
        }),
        ComposerEffect::Paste => link.handle.update(|_: &mut LiveApp, tx: &mut Tx| {
            tx.read_clipboard(|app: &mut LiveApp, content, _: &mut Tx| {
                if let Some(image) = content.image() {
                    app.push(Effect::Composer(ComposerEffect::Save(image.png().to_vec())));
                    settle(app);
                }
            });
        }),
        ComposerEffect::Save(png) => {
            let dir = s.paths.tmp.clone();
            answer_with(link, async move {
                ComposerEvent::Chosen(off_thread(move || save_pasted(&dir, &png)).await)
            });
        },
        ComposerEffect::Check(paths) => answer_with(link, async move {
            let read =
                off_thread(move || Ok(paths.into_iter().map(check_attachment).collect())).await;
            ComposerEvent::Checked(read.unwrap_or_else(|cause| {
                vec![Err(Refusal {
                    name: DIALOG.to_owned(),
                    cause: cause.to_string(),
                })]
            }))
        }),
        ComposerEffect::Commands(dir) => answer_with(link, async move {
            ComposerEvent::Commands(s.engine.commands(&dir).await.map_err(LiveError::from))
        }),
        ComposerEffect::Files(dir) => answer_with(link, async move {
            ComposerEvent::Files(off_thread(move || project_files(&dir)).await)
        }),
    }
}

// Why: the window's root takes a drop anywhere; the composer glows while
// the drag is over the window.
pub fn drop_zone(root: El) -> El {
    root.on_drop_files(|app: &mut LiveApp, files: &[PathBuf], _: &mut Tx| {
        app.composing.dragging = false;
        app.push(Effect::Composer(ComposerEffect::Check(files.to_vec())));
    })
    .on_drop_hover(|app: &mut LiveApp, over: bool, _: &mut Tx| app.composing.dragging = over)
}

impl LiveApp {
    #[must_use]
    pub fn composer_extras(&self) -> ComposerExtras {
        ComposerExtras {
            dropping: self.composing.dragging,
            model_chip: !self.model_locked(),
            ..ComposerExtras::default()
        }
    }

    // Why: the model a send goes to reads images unless its catalogue entry
    // says it does not; a model not listed is not refused.
    fn reads_images(&self) -> bool {
        let id = self.model.as_deref().or_else(|| {
            self.open
                .as_ref()
                .and_then(|o| o.session.as_ref())
                .and_then(|s| s.model.as_deref())
        });
        id.and_then(|id| self.models.iter().find(|m| m.id == id))
            .is_none_or(|m| m.supports.images)
    }

    pub fn on_composer(&mut self, event: ComposerEvent) {
        match event {
            ComposerEvent::Chosen(Ok(Some(paths))) => {
                self.push(Effect::Composer(ComposerEffect::Check(paths)));
            },
            ComposerEvent::Chosen(Ok(None)) => {},
            ComposerEvent::Chosen(Err(cause)) => self.refuse(Refusal {
                name: DIALOG.to_owned(),
                cause: cause.to_string(),
            }),
            ComposerEvent::Checked(files) => {
                for file in files {
                    match file {
                        Ok(checked) => self.take_file(checked),
                        Err(refusal) => self.refuse(refusal),
                    }
                }
            },
            ComposerEvent::Commands(read) => self.composing.commands = Some(read),
            ComposerEvent::Files(read) => self.composing.files = Some(read),
        }
    }

    fn take_file(&mut self, CheckedFile { path, detail }: CheckedFile) {
        let name = file_name_of(&path);
        if detail.kind == AttachmentKind::Image && !self.reads_images() {
            let model = self.model_name().unwrap_or("This model").to_owned();
            self.refuse(Refusal {
                name,
                cause: format!("{model} does not read images"),
            });
            return;
        }
        let composer = &mut self.composer;
        if composer
            .attachments
            .iter()
            .any(|a| attachment_name(a) == name)
        {
            return;
        }
        composer.refused.retain(|r| r.name != name);
        composer.attachments.push(AttachmentInput::Path(path));
        composer.details.insert(name, detail);
    }

    fn refuse(&mut self, refusal: Refusal) {
        let refused = &mut self.composer.refused;
        refused.retain(|r| r.name != refusal.name);
        refused.push(refusal);
    }
}
