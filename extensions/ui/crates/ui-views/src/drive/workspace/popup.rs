//! The comment popup: a flyout beside the paragraph's margin (never over its
//! words when there is room beside them) holding the thread a mark opened,
//! its comments, replies, Resolve or Reopen and the reply field, or, for a
//! new comment on that paragraph, the note field and Send. A send in flight
//! shows on its button; one the instance refused says why. Escape or a
//! press outside closes it.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::flyout::{Flyout, Placement};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::margin_mark::margin_key;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Key, KeyEvent, Tx, col, row};

use super::comments::thread;
use super::model::WorkspaceDocument;
use super::words::WorkspaceWords as W;
use super::{WorkspaceHost, WorkspaceIntent, WorkspaceParts};
use crate::drive::ThreadAct;
use crate::drive::preview::muted;
use crate::transcript::explain;

const POPUP_KEY: &str = "comment-popup";

pub(super) fn comment_popup<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
    layer: &mut Vec<El>,
) {
    let Some(at) = &doc.popup else {
        return;
    };
    let send = host.send;
    let held = at
        .thread
        .as_ref()
        .and_then(|id| doc.threads.list().iter().find(|th| &th.id == id));
    let (title, body) = match held {
        Some(th) => (W::Comments, thread(t, doc, th, parts, host)),
        None => (W::NewComment, note(t, doc, parts, host)),
    };
    let words = title.text(doc.locale);
    Flyout::new(POPUP_KEY, margin_key(at.paragraph), words)
        .title(words)
        .placement(Placement::RightStart)
        .size_class(parts.size)
        .child(body)
        .on_close(move |state: &mut S| send(state, WorkspaceIntent::ClosePopup))
        .build(t, layer);
}

fn note<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
) -> El {
    let locale = doc.locale;
    if !doc.can_comment {
        return muted(
            t,
            "comment-popup-note",
            W::ReadOnly.text(locale),
            parts.size,
        );
    }
    let (access, send) = (host.popup, host.send);
    let error = match &doc.comment {
        ThreadAct::Refused { cause } => Some(explain(cause, W::NextThread.text(locale))),
        _ => None,
    };
    let busy = doc.comment == ThreadAct::Sending;
    let input = TextFieldProps::new("comment-popup-field", W::NewComment.text(locale))
        .labelless()
        .autofocus()
        .error(error)
        .disabled(busy)
        .view_with(t, parts.note, access.edit, move |input| {
            input
                .on_change(move |state: &mut S, _| {
                    let draft = (access.edit)(state).text.clone();
                    (access.state)(state).set_draft(draft);
                })
                .on_key(move |state: &mut S, ev: &KeyEvent, _: &mut Tx| {
                    if ev.key != Key::Escape {
                        return false;
                    }
                    send(state, WorkspaceIntent::ClosePopup);
                    true
                })
        });
    let empty = parts.popup.draft().trim().is_empty() && parts.note.text.trim().is_empty();
    let button = ButtonProps::new("comment-popup-send", W::SendComment.text(locale))
        .kind(ButtonKind::Primary)
        .size(ButtonSize::Small)
        .disabled(empty)
        .busy(busy)
        .view(t, move |state: &mut S| {
            send(state, WorkspaceIntent::SendComment)
        });
    col()
        .w_full()
        .gap(t.layout.space.xs)
        .child(input)
        .child(row().w_full().justify_end().child(button))
}
