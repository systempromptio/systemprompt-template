//! A document exported to a file the person saves: PDF, which core renders
//! from any kind with text, or Markdown, which core writes from a text
//! document, a sheet's tables or a deck's outline. The bytes come from the
//! Drive client and go to the system's save dialog as a download does.

use systemprompt_drive::client::ContentFormat;
use systemprompt_identifiers::DocumentId;
use systemprompt_ui_views::transcript::RowRef;

use super::super::super::runner::ServiceLink;
use super::super::super::{Effect, Event, LiveApp};
use super::super::ui::{DriveUiEffect, DriveUiEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportAs {
    Pdf,
    Markdown,
}

impl ExportAs {
    #[must_use]
    pub const fn format(self) -> ContentFormat {
        match self {
            Self::Pdf => ContentFormat::Pdf,
            Self::Markdown => ContentFormat::Markdown,
        }
    }

    const fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Markdown => "md",
        }
    }

    // Why: the saved file keeps the document's name with the export's own
    // extension in place of the stored one.
    #[must_use]
    pub fn file_name(self, name: &str) -> String {
        let stem = name
            .rsplit_once('.')
            .filter(|(stem, _)| !stem.is_empty())
            .map_or(name, |(stem, _)| stem);
        format!("{stem}.{}", self.extension())
    }
}

pub(crate) fn export_row(app: &mut LiveApp, row: &RowRef, kind: ExportAs) {
    let Ok(document) = DocumentId::try_new(row.0.clone()) else {
        return;
    };
    let name = app
        .drive
        .section
        .entry(row)
        .map_or_else(|| row.0.clone(), |entry| entry.name.clone());
    export(app, document, &name, kind);
}

pub(crate) fn export_open(app: &mut LiveApp, kind: ExportAs) {
    let Some((document, name)) = app
        .drive
        .open
        .as_ref()
        .map(|o| (o.id.clone(), o.name.clone()))
    else {
        return;
    };
    export(app, document, &name, kind);
}

fn export(app: &mut LiveApp, document: DocumentId, name: &str, kind: ExportAs) {
    app.push(Effect::DriveUi(DriveUiEffect::Export {
        document,
        name: kind.file_name(name),
        format: kind.format(),
    }));
}

// Why: the answer is the download's, so a refusal is told as a download's
// and the bytes reach the same save dialog.
pub(crate) fn run(
    link: &'static ServiceLink,
    (document, name, format): (DocumentId, String, ContentFormat),
) {
    link.spawn_task("document export", async move {
        let bytes = match link.services.person.client(&link.services.drive) {
            Ok(client) => client
                .content(&document, format, None)
                .await
                .map(|read| read.bytes)
                .map_err(|error| tracing::warn!(%error, "the document was not exported"))
                .ok(),
            Err(_) => None,
        };
        link.post(Event::DriveUi(DriveUiEvent::Downloaded { name, bytes }));
    });
}
