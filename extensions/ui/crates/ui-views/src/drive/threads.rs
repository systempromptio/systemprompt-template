//! The open document's comment threads under its revisions: each thread's
//! comments in order with who wrote them and when, resolved threads marked
//! so, and on an open thread Reply and Resolve. A press in flight shows on
//! its button; one the instance refused says why under the thread. Without
//! a reply field lent by the host the threads are read only.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::reference::reference_row;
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
use super::strings::DriveWords as W;
use super::workspace::mention_text;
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

fn comment_row<S: 'static>(
    t: &Tokens,
    line: &CommentLine,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let key = format!("comment-{}", line.id.as_str());
    let ago = strings::ago(locale, line.when.ago_ms);
    col()
        .key(key.clone())
        .role("listitem")
        .label(strings::comment_label(
            locale,
            &line.author,
            &mention_text(&line.body),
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
            typography::body(t, size, mention_text(&line.body))
                .wrap()
                .a11y_hidden(),
        )
        .children(reference_row(
            t,
            (&key, &line.body),
            size,
            (send, DriveIntent::OpenReference),
        ))
}

fn refusal_notice(
    t: &Tokens,
    key: String,
    act: &ThreadAct,
    (size, locale): (SizeClass, Locale),
) -> Option<El> {
    let ThreadAct::Refused { cause } = act else {
        return None;
    };
    Some(
        InlineNotice::new(key, explain(cause, W::NextThread.text(locale)))
            .size_class(size)
            .build(t),
    )
}

fn reply_field<S: 'static>(
    t: &Tokens,
    thread: &ThreadLine,
    reply: ReplyBox<'_, S>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let id = thread.id.as_str();
    let sending = thread.reply == ThreadAct::Sending;
    let field = TextFieldProps::new(REPLY_KEY, W::ReplyField.text(locale))
        .placeholder(W::ReplyField.text(locale))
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
                W::SendReply.text(locale),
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
                W::CancelReply.text(locale),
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

#[expect(
    clippy::too_many_lines,
    reason = "one element tree or match, read top to bottom"
)]
fn thread<S: 'static>(
    t: &Tokens,
    thread: &ThreadLine,
    reply: Option<ReplyBox<'_, S>>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let s = &t.layout.space;
    let id = thread.id.as_str();
    let mut group = col()
        .key(format!("thread-{id}"))
        .role("group")
        .label(W::Comments.text(locale))
        .w_full()
        .gap(s.xs)
        .child(
            col()
                .role("list")
                .label(W::Comments.text(locale))
                .w_full()
                .gap(s.xs)
                .children(
                    thread
                        .comments
                        .iter()
                        .map(|c| comment_row(t, c, (size, locale), send)),
                ),
        );
    if thread.resolved {
        return group.child(row().child(chip(
            t,
            W::Resolved.text(locale),
            ChipTone::Success,
            size,
        )));
    }
    let mut actions = row().key(format!("thread-acts-{id}")).gap(s.xs);
    if reply.is_some() && !thread.replying {
        actions = actions.child(thread_button(
            t,
            (
                format!("thread-reply-{id}"),
                W::Reply.text(locale),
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
            W::ResolveThread.text(locale),
            ButtonKind::Secondary,
        ),
        resolving,
        size,
        (send, DriveIntent::ResolveThread(thread.id.clone())),
    ));
    group = group.child(actions);
    if let Some(reply) = reply.filter(|_| thread.replying) {
        group = group.child(reply_field(t, thread, reply, (size, locale), send));
    }
    let notices = [
        refusal_notice(
            t,
            format!("thread-reply-failed-{id}"),
            &thread.reply,
            (size, locale),
        ),
        refusal_notice(
            t,
            format!("thread-resolve-failed-{id}"),
            &thread.resolve,
            (size, locale),
        ),
    ];
    group.children(notices.into_iter().flatten())
}

pub(super) fn threads<S: 'static>(
    t: &Tokens,
    threads: &PreviewThreads,
    reply: Option<ReplyBox<'_, S>>,
    (size, locale): (SizeClass, Locale),
    send: Dispatch<S>,
) -> El {
    let group = section(t, THREADS_KEY, W::Comments.text(locale), size);
    match threads {
        PreviewThreads::Loading => group.child(
            Skeleton::new("threads-lines", W::CommentsLoading.text(locale))
                .lines(LOADING_LINES)
                .build(t)
                .a11y_hidden(),
        ),
        PreviewThreads::Failed { cause } => group.child(
            InlineNotice::new(
                "threads-failed",
                explain(cause, W::NextPreview.text(locale)),
            )
            .size_class(size)
            .build(t),
        ),
        PreviewThreads::Ready(list) if list.is_empty() => {
            group.child(muted(t, "no-threads", W::NoComments.text(locale), size))
        },
        PreviewThreads::Ready(list) => group.children(
            list.iter()
                .map(|line| thread(t, line, reply, (size, locale), send)),
        ),
    }
}
