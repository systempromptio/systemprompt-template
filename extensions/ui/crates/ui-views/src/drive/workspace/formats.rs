//! The viewers of the formats past text: an image and a PDF page from the
//! pixels the host decodes, a file of another kind offered for download,
//! and a failed read.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Pixels, col, el, row};
use systemprompt_ui_components::typography;

use super::WorkspaceIntent;
use super::bar::action;
use super::model::{DocBody, WorkspaceDocument};
use super::viewer::{BODY_LINES, Ctx, download, note};
use super::words::WorkspaceWords as W;
use crate::transcript::explain;

// Why: the formats read without marks: a file of another kind offered
// for download, and a failed read.
pub(super) fn read_only<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    slot: El,
    cx: Ctx<S>,
) -> El {
    let (size, locale, _) = cx;
    match &doc.body {
        DocBody::Unknown => slot
            .child(note(t, "workspace-unknown", W::Unknown.text(locale), size))
            .child(row().child(download(t, cx))),
        DocBody::Unviewable => slot
            .child(note(
                t,
                "workspace-unviewable",
                W::Unviewable.text(locale),
                size,
            ))
            .child(row().child(download(t, cx))),
        DocBody::Failed { cause } => slot.child(
            InlineNotice::new("workspace-failed", explain(cause, W::NextOpen.text(locale)))
                .size_class(size)
                .build(t),
        ),
        DocBody::Missing { cause } => slot.child(
            InlineNotice::new("workspace-missing", cause.clone())
                .size_class(size)
                .build(t),
        ),
        _ => slot,
    }
}

pub(super) fn picture(
    t: &Tokens,
    key: &str,
    label: &str,
    pixels: Option<&Pixels>,
    waiting: &str,
) -> El {
    pixels.map_or_else(
        || {
            col()
                .key(key.to_owned())
                .role("status")
                .label(waiting.to_owned())
                .busy(true)
                .w_full()
                .child(
                    Skeleton::new(format!("{key}-waiting"), waiting.to_owned())
                        .lines(BODY_LINES)
                        .build(t)
                        .a11y_hidden(),
                )
        },
        |p| {
            el().key(key.to_owned())
                .role("img")
                .label(label.to_owned())
                .w_full()
                .pixels(p)
        },
    )
}

pub(super) fn pdf_bar<S: 'static>(
    t: &Tokens,
    (page, pages, label): (u32, u32, &str),
    cx: Ctx<S>,
) -> El {
    let (size, locale, send) = cx;
    row()
        .key("pdf-bar")
        .w_full()
        .gap(t.layout.space.sm)
        .center_y()
        .child(action(
            t,
            (
                "pdf-previous",
                W::PdfPrevious.text(locale),
                ButtonKind::Ghost,
            ),
            (page <= 1, size),
            (send, WorkspaceIntent::PreviousPage),
        ))
        .child(typography::meta(t, size, label.to_owned()).key("pdf-at"))
        .child(action(
            t,
            ("pdf-next", W::PdfNext.text(locale), ButtonKind::Ghost),
            (page >= pages, size),
            (send, WorkspaceIntent::NextPage),
        ))
        .child(el().grow(1.0))
        .child(download(t, cx))
}
