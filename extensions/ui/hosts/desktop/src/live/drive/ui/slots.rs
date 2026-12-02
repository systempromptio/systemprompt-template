//! The host slots of the Drive's views filled from the platform: the open
//! PDF's page, the live page's web pane and the browser's thumbnails.

use systemprompt_drive::view::DocumentItem;
use systemprompt_ui_views::components::theme::rune::{El, el};
use systemprompt_ui_views::drive::live_page::LiveFrame;
use systemprompt_ui_views::drive::workspace::DocBody;

use crate::platform::pdf::pages::PdfShown;
use crate::platform::pdf::raster::{PdfCapability, capability};
use crate::platform::thumbs::{ThumbKey, Thumbs};
use crate::platform::webview::slot::SlotView;

// Why: a PDF this device cannot render (no pdfium, or a fault) is offered for
// download.
#[must_use]
pub fn pdf_body(shown: PdfShown) -> DocBody {
    if capability() == PdfCapability::Missing {
        return DocBody::Unviewable;
    }
    match shown {
        PdfShown::Fetching => DocBody::Loading,
        PdfShown::Rendering { page, count } => DocBody::Pdf {
            page,
            count,
            image: None,
        },
        PdfShown::Page { page, count, image } => DocBody::Pdf {
            page,
            count,
            image: Some(*image),
        },
        PdfShown::Failed(_) => DocBody::Unviewable,
    }
}

// Why: a pane the system refused offers Retry, as a build without web views
// does.
#[must_use]
pub const fn live_frame(view: SlotView) -> LiveFrame {
    match view {
        SlotView::Pending => LiveFrame::Pending,
        SlotView::Shown(pane) => LiveFrame::Shown { pane },
        SlotView::Unavailable | SlotView::Failed => LiveFrame::Unavailable,
    }
}

// Why: a listing names no revision, so its last change stands for one.
#[must_use]
pub fn thumb_key(item: &DocumentItem) -> ThumbKey {
    ThumbKey {
        document: item.id.to_string(),
        revision: item.updated_at.clone(),
    }
}

#[must_use]
pub fn thumb_slot(thumbs: &Thumbs, item: &DocumentItem) -> Option<El> {
    thumbs.image(&thumb_key(item)).map(|pixels| {
        el().key(format!("drive-thumb-{}", item.id))
            .role("img")
            .label(item.name.clone())
            .pixels(pixels)
    })
}
