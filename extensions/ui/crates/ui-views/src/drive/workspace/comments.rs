//! The Comments tab: Open or Resolved, New comment where the reader may
//! comment, and each thread with the words it is anchored to, its comments,
//! and Reply (a mention field naming the people the host lends), Resolve
//! or Reopen. A press in flight shows on its button; one the instance
//! refused says why under the thread.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::ChipTone;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::mention_field::Person;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Tx, col, row};
use systemprompt_ui_components::typography;

use super::bar::action;
use super::comment_body::{comment_body, plain_text};
use super::model::{CommentFilter, DocThread, DocThreads, WorkspaceDocument};
use super::reply::{refused, reply};
use super::words::{WorkspaceWords as W, count, one};
use super::{Send, WorkspaceHost, WorkspaceIntent, WorkspaceParts};
use crate::drive::marks::chip;
use crate::drive::preview::{muted, section};
use crate::drive::strings::comment_label;
use crate::drive::{CommentLine, ThreadAct, ago_words};
use crate::transcript::{RowRef, explain};

const COMMENTS_KEY: &str = "workspace-comments";
const FILTER_KEY: &str = "workspace-comment-filter";

// Why: the skeleton's lines stand for one short thread.
const LOADING_LINES: usize = 2;

type Cx = (SizeClass, Locale);

pub(super) fn comments<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
) -> El {
    let cx = (parts.size, doc.locale);
    let locale = doc.locale;
    let mut group = section(t, COMMENTS_KEY, W::Comments.text(locale), parts.size);
    let list = match &doc.threads {
        DocThreads::Loading => {
            return group.child(
                Skeleton::new("comments-lines", W::CommentsLoading.text(locale))
                    .lines(LOADING_LINES)
                    .build(t)
                    .a11y_hidden(),
            );
        },
        DocThreads::Failed { cause } => {
            return group.child(
                InlineNotice::new(
                    "comments-failed",
                    explain(cause, W::NextComments.text(locale)),
                )
                .size_class(parts.size)
                .build(t),
            );
        },
        DocThreads::Ready(list) => list,
    };
    group = group.child(filter(t, doc, list, (parts.size, host.send)));
    group = group.child(writing(t, doc, cx, host.send));
    let resolved = doc.filter == CommentFilter::Resolved;
    let shown: Vec<&DocThread> = list.iter().filter(|th| th.resolved == resolved).collect();
    if shown.is_empty() {
        let word = if resolved { W::NoResolved } else { W::NoOpen };
        return group.child(muted(t, "no-comments", word.text(locale), parts.size));
    }
    group.children(shown.into_iter().map(|th| thread(t, doc, th, parts, host)))
}

fn filter<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    list: &[DocThread],
    (size, send): (SizeClass, Send<S>),
) -> El {
    let locale = doc.locale;
    let open = list.iter().filter(|th| !th.resolved).count();
    let resolved = doc.filter == CommentFilter::Resolved;
    let kind = |on: bool| {
        if on {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        }
    };
    row()
        .key(FILTER_KEY)
        .role("group")
        .label(W::Filter.text(locale))
        .gap(t.layout.space.xs)
        .child(action(
            t,
            (
                "filter-open",
                &count(W::FilterOpen, locale, open),
                kind(!resolved),
            ),
            (false, size),
            (send, WorkspaceIntent::ShowOpenComments),
        ))
        .child(action(
            t,
            (
                "filter-resolved",
                &count(W::FilterResolved, locale, list.len() - open),
                kind(resolved),
            ),
            (false, size),
            (send, WorkspaceIntent::ShowResolvedComments),
        ))
}

// Why: a reader who may comment gets New comment, on the paragraph being
// read; one who may only read, or a body that takes none, is told so.
fn writing<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    (size, locale): Cx,
    send: Send<S>,
) -> El {
    if !doc.body.takes_comments() {
        return muted(t, "comments-off", W::PdfNoComments.text(locale), size);
    }
    if !doc.can_comment {
        return muted(t, "comments-read-only", W::ReadOnly.text(locale), size);
    }
    // Why: the heading being read is a place in the outline; the comment
    // goes on the paragraph that heading stands at.
    let paragraph = doc
        .reading
        .and_then(|n| doc.outline.get(n))
        .map_or(0, |h| h.paragraph);
    let at = RowRef(paragraph.to_string());
    row().child(action(
        t,
        (
            "comment-new",
            W::NewComment.text(locale),
            ButtonKind::Secondary,
        ),
        (false, size),
        (send, WorkspaceIntent::CommentOn(at)),
    ))
}

fn comment_row<S: 'static>(
    t: &Tokens,
    line: &CommentLine,
    people: &[Person],
    (size, locale): Cx,
) -> El {
    let ago = ago_words(locale, line.when.ago_ms);
    col()
        .key(format!("comment-{}", line.id.as_str()))
        .role("listitem")
        .label(comment_label(
            locale,
            &line.author,
            &plain_text(&line.body, people),
            &line.when.absolute,
        ))
        .w_full()
        .gap(t.layout.space.xxs)
        .child(
            typography::meta(t, size, format!("{}, {ago}", line.author))
                .truncate()
                .a11y_hidden(),
        )
        .child(comment_body::<S>(
            t,
            &format!("comment-body-{}", line.id.as_str()),
            &line.body,
            people,
            (size, locale),
        ))
}

// Why: the words a thread is anchored to are a press that selects it,
// scrolls the page to its paragraph and marks the paragraph's mark current.
fn anchor<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    th: &DocThread,
    (size, locale): Cx,
    send: Send<S>,
) -> Option<El> {
    let a = th.anchor.as_ref()?;
    let Some(paragraph) = a.paragraph else {
        let gone = W::CommentGone.text(locale);
        return Some(typography::meta(t, size, gone).key("thread-anchor").wrap());
    };
    let kind = if doc.selected.as_ref() == Some(&th.id) {
        ButtonKind::Secondary
    } else {
        ButtonKind::Ghost
    };
    let id = th.id.clone();
    let target = doc.blocks.get(paragraph).cloned();
    let select = ButtonProps::new(
        format!("thread-select-{}", th.id.as_str()),
        one(W::AnchorOn, locale, ("quote", &a.quote)),
    )
    .kind(kind)
    .size(ButtonSize::Small)
    .truncate()
    .view_tx(t, move |state: &mut S, tx: &mut Tx| {
        send(state, WorkspaceIntent::SelectThread(id.clone()));
        if let Some(part) = &target {
            tx.scroll_into_view(part.clone());
        }
    });
    Some(row().key("thread-anchor").w_full().child(select))
}

pub(super) fn thread<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    th: &DocThread,
    parts: WorkspaceParts<'_>,
    host: WorkspaceHost<S>,
) -> El {
    let cx = (parts.size, doc.locale);
    let (size, locale) = cx;
    let s = &t.layout.space;
    let id = th.id.as_str();
    let send = host.send;
    let mut group = col()
        .key(format!("thread-{id}"))
        .role("group")
        .label(W::Comments.text(locale))
        .w_full()
        .gap(s.xs);
    if let Some(quote) = anchor(t, doc, th, cx, send) {
        group = group.child(quote);
    }
    group = group.child(
        col()
            .role("list")
            .label(W::Comments.text(locale))
            .w_full()
            .gap(s.xs)
            .children(
                th.comments
                    .iter()
                    .map(|c| comment_row::<S>(t, c, &doc.people, cx)),
            ),
    );
    let mut acts = row().key(format!("thread-acts-{id}")).gap(s.xs).center_y();
    let busy = th.resolve == ThreadAct::Sending;
    if th.resolved {
        acts = acts
            .child(chip(t, W::Resolved.text(locale), ChipTone::Success, size))
            .child(action(
                t,
                (
                    &format!("thread-reopen-{id}"),
                    W::Reopen.text(locale),
                    ButtonKind::Secondary,
                ),
                (busy || !doc.can_comment, size),
                (send, WorkspaceIntent::Reopen(th.id.clone())),
            ));
    } else {
        if doc.can_comment && !th.replying {
            acts = acts.child(action(
                t,
                (
                    &format!("thread-reply-{id}"),
                    W::Reply.text(locale),
                    ButtonKind::Secondary,
                ),
                (false, size),
                (send, WorkspaceIntent::ReplyTo(th.id.clone())),
            ));
        }
        acts = acts.child(action(
            t,
            (
                &format!("thread-resolve-{id}"),
                W::Resolve.text(locale),
                ButtonKind::Secondary,
            ),
            (busy || !doc.can_comment, size),
            (send, WorkspaceIntent::Resolve(th.id.clone())),
        ));
    }
    group = group.child(acts);
    if th.replying && doc.can_comment && !th.resolved {
        group = group.child(reply(t, doc, th, parts, host));
    }
    let notices = [
        refused(t, format!("thread-reply-failed-{id}"), &th.reply, cx),
        refused(t, format!("thread-resolve-failed-{id}"), &th.resolve, cx),
    ];
    group.children(notices.into_iter().flatten())
}
