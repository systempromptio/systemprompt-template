//! The reader's comments: each thread read top to bottom, a reply to the
//! document or to one comment, and the box that keeps a refused draft.

use systemprompt_models::documents::client::{DriveComment, ThumbnailKind};
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography::{TextRole, role};

use super::super::super::{Ctx, control, touch};
use super::list::status;
use super::strings::LibraryWords as W;
use super::{say, word};
use crate::state::PhoneState;
use crate::state::library::{LibraryState, Load};

fn author(s: &PhoneState, comment: &DriveComment) -> String {
    comment
        .author_name
        .clone()
        .unwrap_or_else(|| word(s, W::Someone).to_owned())
}

fn comment(c: &Ctx<'_>, s: &PhoneState, item: &DriveComment, can_write: bool) -> El {
    let t = c.t;
    let who = author(s, item);
    let mut words = say(s, W::Wrote, &[("author", &who), ("body", &item.body)]);
    let resolved = item.resolved_at.is_some();
    if resolved {
        words = format!("{words}, {}", word(s, W::Resolved));
    }
    let indent = if item.parent_id.is_some() {
        t.layout.space.lg
    } else {
        t.layout.space.none
    };
    let mut card = col()
        .key(format!("comment-{}", item.id.as_str()))
        .w_full()
        .pl(t.layout.space.md + indent)
        .pr(t.layout.space.md)
        .py(t.layout.space.sm)
        .gap(t.layout.space.xxs)
        .label(words)
        .child(
            role(t, c.size, TextRole::Meta, who)
                .color(t.phone.text_tertiary)
                .a11y_hidden(),
        )
        .child(
            role(t, c.size, TextRole::Body, item.body.clone())
                .color(if resolved {
                    t.phone.text_tertiary
                } else {
                    t.phone.text
                })
                .wrap()
                .a11y_hidden(),
        );
    if can_write && item.parent_id.is_none() {
        let id = item.id.clone();
        card = card.child(touch(
            ButtonProps::new(format!("reply-{}", item.id.as_str()), word(s, W::Reply))
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .view(t, move |s: &mut PhoneState| {
                    s.library_reply_to(Some(id.clone()));
                }),
            c,
        ));
    }
    card
}

// Why: replies are drawn under the comment they answer, in the order made.
fn threads(lib: &LibraryState) -> Vec<&DriveComment> {
    let all = &lib.reader.comments.comments;
    let mut out = Vec::with_capacity(all.len());
    for root in all.iter().filter(|item| item.parent_id.is_none()) {
        out.push(root);
        out.extend(
            all.iter()
                .filter(|item| item.parent_id.as_ref() == Some(&root.id)),
        );
    }
    out
}

fn composer(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let reader = &s.library.reader;
    let mut out = Vec::new();
    if let Some(parent) = &reader.replying_to {
        let who = reader
            .comments
            .comments
            .iter()
            .find(|item| &item.id == parent)
            .map_or_else(|| word(s, W::Someone).to_owned(), |item| author(s, item));
        out.push(grouped::section_label(
            c.t,
            "replying-to",
            say(s, W::ReplyTo, &[("author", &who)]),
        ));
        out.push(touch(
            ButtonProps::new("cancel-reply", word(s, W::CancelReply))
                .size(control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, PhoneState::library_clear_reply),
            c,
        ));
    }
    out.push(
        TextFieldProps::new("reply", word(s, W::CommentField))
            .placeholder(word(s, W::CommentField))
            .view(c.t, &reader.reply, |s: &mut PhoneState| {
                &mut s.library.reader.reply
            }),
    );
    out.push(touch(
        ButtonProps::new("send-reply", word(s, W::Send))
            .size(control(c.size))
            .kind(ButtonKind::Primary)
            .busy(reader.sending)
            .disabled(reader.sending)
            .view(c.t, PhoneState::library_send_reply),
        c,
    ));
    out
}

pub(super) fn pane(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    let reader = &s.library.reader;
    let pdf = reader
        .detail
        .as_ref()
        .is_some_and(|d| ThumbnailKind::from_mime(&d.document.mime_type) == ThumbnailKind::Pdf);
    let can_write = !pdf
        && reader
            .detail
            .as_ref()
            .is_some_and(|d| matches!(d.my_access.as_str(), "owner" | "edit" | "comment"));
    let mut out = vec![grouped::section_label(
        c.t,
        "comments-heading",
        word(s, W::PaneComments),
    )];
    match &reader.comments_load {
        Load::Loading => out.push(status(
            c,
            "comments-loading",
            word(s, W::CommentsLoading).to_owned(),
        )),
        Load::Failed(why) => out.push(
            InlineNotice::new(
                "comments-failed",
                format!("{} {why}", word(s, W::CommentsFailed)),
            )
            .size_class(c.size)
            .build(c.t),
        ),
        Load::Ready => {},
    }
    let shown = threads(&s.library);
    if shown.is_empty() && reader.comments_load == Load::Ready {
        out.push(status(
            c,
            "comments-empty",
            word(s, W::NoComments).to_owned(),
        ));
    }
    out.extend(shown.into_iter().map(|item| comment(c, s, item, can_write)));
    if pdf {
        out.push(status(
            c,
            "comments-pdf",
            word(s, W::PdfNoComments).to_owned(),
        ));
    } else if can_write {
        out.extend(composer(c, s));
    } else if reader.detail.is_some() {
        out.push(status(
            c,
            "comments-read-only",
            word(s, W::ReadOnly).to_owned(),
        ));
    }
    out
}
