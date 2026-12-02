//! The comment popup: the kit's anchored popover at the paragraph the
//! reader asked to comment on, its note sent as a new thread there. A send
//! in flight shows on its button; one the instance refused says why.

use systemprompt_ui_components::anchored_popover::AnchoredPopover;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{WorkspaceHost, WorkspaceIntent, WorkspaceParts};
use crate::drive::ThreadAct;
use crate::transcript::explain;

const POPUP_KEY: &str = "comment-popup";

pub(super) fn comment_popup<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    layer: &mut Vec<El>,
) {
    let send = host.send;
    let locale = doc.locale;
    let error = match &doc.comment {
        ThreadAct::Refused { cause } => Some(explain(cause, W::NextThread.text(locale))),
        _ => None,
    };
    AnchoredPopover::new(POPUP_KEY, host.popup)
        .title(W::NewComment.text(locale))
        .locale(locale)
        .size_class(parts.size)
        .editable(doc.can_comment)
        .busy(doc.comment == ThreadAct::Sending)
        .error(error)
        .on_send(move |state: &mut S| send(state, WorkspaceIntent::SendComment))
        .build(t, parts.popup, parts.note, layer);
}
