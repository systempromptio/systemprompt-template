//! A thread's reply under it: the kit's mention field naming the people the
//! host lends, Send and Cancel, and the notice for a press refused.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mention_field::MentionField;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, row};

use super::bar::action;
use super::comment_body::{composer_note, note_view};
use super::model::{DocThread, WorkspaceDocument};
use super::words::WorkspaceWords as W;
use super::{WorkspaceHost, WorkspaceIntent, WorkspaceParts};
use crate::drive::ThreadAct;
use crate::transcript::explain;

const REPLY_FIELD_KEY: &str = "thread-reply";

type Cx = (SizeClass, Locale);

pub(super) fn refused(t: &Tokens, key: String, act: &ThreadAct, (size, locale): Cx) -> Option<El> {
    let ThreadAct::Refused { cause } = act else {
        return None;
    };
    Some(
        InlineNotice::new(key, explain(cause, W::NextThread.text(locale)))
            .size_class(size)
            .build(t),
    )
}

pub(super) fn reply<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    th: &DocThread,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
) -> El {
    let (size, locale) = (parts.size, doc.locale);
    let id = th.id.as_str();
    let sending = th.reply == ThreadAct::Sending;
    let field = MentionField::new(REPLY_FIELD_KEY, W::ReplyField.text(locale))
        .people(doc.people.clone())
        .locale(locale)
        .size_class(size)
        .disabled(sending)
        .view(t, parts.reply, host.reply);
    let send = host.send;
    let note = composer_note(
        &parts.reply.edit.text,
        &doc.people,
        &doc.unshared,
        doc.can_share,
    );
    let held = note.as_ref().is_some_and(|n| n.blocked);
    col()
        .key(format!("reply-{id}"))
        .w_full()
        .gap(t.layout.space.xs)
        .child(field)
        .children(note.map(|n| note_view(t, format!("reply-note-{id}"), &n, (size, locale))))
        .child(
            row()
                .gap(t.layout.space.xs)
                .child(action(
                    t,
                    (
                        &format!("reply-send-{id}"),
                        W::SendReply.text(locale),
                        ButtonKind::Primary,
                    ),
                    (sending || held, size),
                    (send, WorkspaceIntent::SendReply),
                ))
                .child(action(
                    t,
                    (
                        &format!("reply-cancel-{id}"),
                        W::CancelReply.text(locale),
                        ButtonKind::Ghost,
                    ),
                    (false, size),
                    (send, WorkspaceIntent::CancelReply),
                )),
        )
}
