//! The viewers of the formats past text: an image and a PDF page from the
//! pixels the host decodes, sheets and slides read only for now, a file of
//! another kind offered for download, and a failed read.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::table::{DataTable, TableColumn};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Pixels, col, el, row};
use systemprompt_ui_components::typography;

use super::WorkspaceIntent;
use super::bar::action;
use super::model::{DocBody, SheetGrid, SlideText, WorkspaceDocument};
use super::viewer::{BODY_LINES, Ctx, download, note};
use super::words::{WorkspaceWords as W, one};
use crate::transcript::explain;

// Why: the formats read without marks: sheets and slides read only for
// now, a file of another kind offered for download, and a failed read.
pub(super) fn read_only<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    slot: El,
    cx: Ctx<S>,
) -> El {
    let (size, locale, _) = cx;
    match &doc.body {
        DocBody::Sheets(sheets) => slot
            .child(note(
                t,
                "workspace-read-only",
                W::ReadOnlyFormat.text(locale),
                size,
            ))
            .children(sheets.iter().enumerate().map(|(i, g)| sheet(t, i, g))),
        DocBody::Slides(slides) => slot
            .child(note(
                t,
                "workspace-read-only",
                W::ReadOnlyFormat.text(locale),
                size,
            ))
            .children(
                slides
                    .iter()
                    .enumerate()
                    .map(|(i, s)| slide(t, i, s, (size, locale))),
            ),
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

fn sheet(t: &Tokens, i: usize, grid: &SheetGrid) -> El {
    let mut rows = grid.rows.clone();
    let head = if rows.is_empty() {
        Vec::new()
    } else {
        rows.remove(0)
    };
    let columns = head
        .into_iter()
        .enumerate()
        .map(|(j, name)| TableColumn::new(format!("col-{j}"), name, false))
        .collect();
    DataTable::new(format!("sheet-{i}"), grid.name.clone())
        .caption(grid.name.clone())
        .columns(columns)
        .rows(rows)
        .build(t)
}

fn slide(t: &Tokens, i: usize, text: &SlideText, (size, locale): (SizeClass, Locale)) -> El {
    let number = (i + 1).to_string();
    col()
        .key(format!("slide-{i}"))
        .role("group")
        .label(one(W::Slide, locale, ("number", &number)))
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::meta(t, size, one(W::Slide, locale, ("number", &number))).a11y_hidden())
        .child(typography::item_title(t, size, text.title.clone()))
        .child(typography::body(t, size, text.body.clone()).wrap())
}
