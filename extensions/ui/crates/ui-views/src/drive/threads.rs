//! The open document's comment threads under its revisions: each thread's
//! comments in order with who wrote them and when, resolved threads marked
//! so, and on an open thread Reply and Resolve. A press in flight shows on
//! its button; one the instance refused says why under the thread. Without
//! a reply field lent by the host the threads are read only.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, row};
use systemprompt_ui_components::typography;

use super::marks::chip;
use super::model::{CommentLine, DrivePreview, PreviewThreads, ThreadAct, ThreadLine};
use super::preview::{muted, preview_with, section};
use super::row::target;
use super::{Dispatch, DriveIntent, strings};
use crate::look;
use crate::transcript::explain;

pub const THREADS_KEY: &str = "preview-threads";
pub const REPLY_KEY: &str = "thread-reply";

// Why: the skeleton's lines stand for one short thread.
const LOADING_LINES: usize = 2;

/// The host's reply field: the text and where an edit to it goes.
#[derive(Debug)]
pub struct ReplyBox<'a, S> {
    pub text: &'a TextEdit,
    pub edit: for<'b> fn(&'b mut S) -> &'b mut TextEdit,
}

impl<S> Clone for ReplyBox<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for ReplyBox<'_, S> {}

pub fn drive_preview_replying<S: 'static>(
    t: &Tokens,
    preview: &DrivePreview,
    reply: ReplyBox<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    preview_with(t, preview, Some(reply), size, send)
}

fn thread_button<S: 'static>(
    t: &Tokens,
    (key, label, kind): (String, &str, ButtonKind),
    sending: bool,
    size: SizeClass,
    (send, intent): (Dispatch<S>, DriveIntent),
) -> El {
    ButtonProps::new(key, label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .busy(sending)
        .disabled(sending)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(look::control_height(t, size).max(target(t, size)))
}

fn comment_row(t: &Tokens, line: &CommentLine, size: SizeClass) -> El {
    let ago = strings::ago(line.when.ago_ms);
    col()
        .key(format!("comment-{}", line.id.as_str()))
        .role("listitem")
        .label(strings::comment_label(
            &line.author,
            &line.body,
            &line.when.absolute,
        ))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            typography::meta(t, size, format!("{}, {ago}", line.author))
                .truncate()
                .a11y_hidden(),
        )
        .child(
            typography::body(t, size, line.body.clone())
                .wrap()
                .a11y_hidden(),
        )
}

fn refusal_notice(t: &Tokens, key: String, act: &ThreadAct, size: SizeClass) -> Option<El> {
    let ThreadAct::Refused { cause } = act else {
        return None;
    };
    Some(
        InlineNotice::new(key, explain(cause, strings::NEXT_THREAD))
            .size_class(size)
            .build(t),
    )
}

fn reply_field<S: 'static>(
    t: &Tokens,
    thread: &ThreadLine,
    reply: ReplyBox<'_, S>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let id = thread.id.as_str();
    let sending = thread.reply == ThreadAct::Sending;
    let field = TextFieldProps::new(REPLY_KEY, strings::REPLY_FIELD)
        .placeholder(strings::REPLY_FIELD)
        .labelless()
        .view_with(t, reply.text, reply.edit, |input| {
            input.on_submit(move |state: &mut S, _| send(state, DriveIntent::SendReply))
        })
        .w_full();
    let buttons = row()
        .gap(s.xs)
        .child(thread_button(
            t,
            (
                format!("reply-send-{id}"),
                strings::SEND_REPLY,
                ButtonKind::Primary,
            ),
            sending,
            size,
            (send, DriveIntent::SendReply),
        ))
        .child(thread_button(
            t,
            (
                format!("reply-cancel-{id}"),
                strings::CANCEL_REPLY,
                ButtonKind::Ghost,
            ),
            false,
            size,
            (send, DriveIntent::CancelReply),
        ));
    col()
        .key(format!("reply-{id}"))
        .w_full()
        .gap(s.xs)
        .child(field)
        .child(buttons)
}

fn thread<S: 'static>(
    t: &Tokens,
    thread: &ThreadLine,
    reply: Option<ReplyBox<'_, S>>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let id = thread.id.as_str();
    let mut group = col()
        .key(format!("thread-{id}"))
        .role("group")
        .label(strings::COMMENTS)
        .w_full()
        .gap(s.xs)
        .child(
            col()
                .role("list")
                .label(strings::COMMENTS)
                .w_full()
                .gap(s.xs)
                .children(thread.comments.iter().map(|c| comment_row(t, c, size))),
        );
    if thread.resolved {
        return group.child(row().child(chip(t, strings::RESOLVED, ChipTone::Success, size)));
    }
    let mut actions = row().key(format!("thread-acts-{id}")).gap(s.xs);
    if reply.is_some() && !thread.replying {
        actions = actions.child(thread_button(
            t,
            (
                format!("thread-reply-{id}"),
                strings::REPLY,
                ButtonKind::Secondary,
            ),
            false,
            size,
            (send, DriveIntent::ReplyTo(thread.id.clone())),
        ));
    }
    let resolving = thread.resolve == ThreadAct::Sending;
    actions = actions.child(thread_button(
        t,
        (
            format!("thread-resolve-{id}"),
            strings::RESOLVE_THREAD,
            ButtonKind::Secondary,
        ),
        resolving,
        size,
        (send, DriveIntent::ResolveThread(thread.id.clone())),
    ));
    group = group.child(actions);
    if let Some(reply) = reply.filter(|_| thread.replying) {
        group = group.child(reply_field(t, thread, reply, size, send));
    }
    let notices = [
        refusal_notice(t, format!("thread-reply-failed-{id}"), &thread.reply, size),
        refusal_notice(
            t,
            format!("thread-resolve-failed-{id}"),
            &thread.resolve,
            size,
        ),
    ];
    group.children(notices.into_iter().flatten())
}

pub(super) fn threads<S: 'static>(
    t: &Tokens,
    threads: &PreviewThreads,
    reply: Option<ReplyBox<'_, S>>,
    size: SizeClass,
    send: Dispatch<S>,
) -> El {
    let group = section(t, THREADS_KEY, strings::COMMENTS, size);
    match threads {
        PreviewThreads::Loading => group.child(
            Skeleton::new("threads-lines", strings::COMMENTS_LOADING)
                .lines(LOADING_LINES)
                .build(t)
                .a11y_hidden(),
        ),
        PreviewThreads::Failed { cause } => group.child(
            InlineNotice::new("threads-failed", explain(cause, strings::NEXT_PREVIEW))
                .size_class(size)
                .build(t),
        ),
        PreviewThreads::Ready(list) if list.is_empty() => {
            group.child(muted(t, "no-threads", strings::NO_COMMENTS, size))
        },
        PreviewThreads::Ready(list) => {
            group.children(list.iter().map(|line| thread(t, line, reply, size, send)))
        },
    }
}
