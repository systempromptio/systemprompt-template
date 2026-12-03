//! The open document's two panels: its comments with the box to add one,
//! and its revisions, each to look at and (for someone who may edit) restore.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::skeleton::{RowKind, skeleton_list};
use systemprompt_ui_components::text_field::TextFieldProps;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, TextEdit, col, el, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::model::{Access, Comment, Revision};
use systemprompt_ui_sections::drive::{DriveIntent, DrivePort, DriveState, Reader};

use super::Cx;
use super::kit::{act, day, failure, held, press, props};
use super::words::DriveWords as W;

// Why: the rows a panel shows while it is read.
const PANEL_ROWS: usize = 3;

fn commenting<P: DrivePort>(port: &mut P) -> &mut TextEdit {
    &mut port.drive().commenting
}

fn byline(locale: Locale, author: &str, at: Option<chrono::DateTime<chrono::Utc>>) -> String {
    at.and_then(|at| day(locale, at))
        .map_or_else(|| author.to_owned(), |when| format!("{author} · {when}"))
}

// Why: a reply stands in from the comment it answers; a resolved comment
// is said as one and can be reopened.
fn comment<P: DrivePort + 'static>(
    t: &Tokens,
    locale: Locale,
    held_comment: &Comment,
    cx: Cx<P>,
) -> El {
    let (size, _) = cx;
    let s = &t.layout.space;
    let mut by = byline(locale, &held_comment.author, held_comment.at);
    if held_comment.resolved {
        by = format!("{by} · {}", W::Resolved.text(locale));
    }
    let (key, words) = if held_comment.resolved {
        (format!("drive-reopen-{}", held_comment.id), W::Reopen)
    } else {
        (format!("drive-resolve-{}", held_comment.id), W::Resolve)
    };
    let said = format!("{by}: {}", held_comment.body);
    col()
        .key(format!("drive-comment-{}", held_comment.id))
        .role("listitem")
        .label(said)
        .w_full()
        .pl(if held_comment.reply { s.lg } else { s.none })
        .gap(s.xxs)
        .child(typography::caption(t, size, by).a11y_hidden())
        .child(
            typography::body(t, size, held_comment.body.clone())
                .wrap()
                .a11y_hidden(),
        )
        .child(row().w_full().child(act(
            t,
            (&key, words.text(locale), ButtonKind::Ghost),
            None,
            cx,
            DriveIntent::SettleComment(held_comment.id.clone()),
        )))
}

pub(super) fn comments<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    open: &Reader,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    let (size, send) = cx;
    let s = &t.layout.space;
    let thread = match &open.comments {
        None => skeleton_list(
            t,
            "drive-comments-loading",
            W::Comments.text(l),
            RowKind::Tall,
            PANEL_ROWS,
        ),
        Some(all) if all.is_empty() => typography::meta(t, size, W::NoComments.text(l))
            .key("drive-comments-empty")
            .wrap(),
        Some(all) => col()
            .key("drive-comments")
            .role("list")
            .label(W::Comments.text(l))
            .w_full()
            .gap(s.sm)
            .children(
                all.iter()
                    .map(|held_comment| comment(t, l, held_comment, cx)),
            ),
    };
    let may = open
        .opened
        .as_ref()
        .is_some_and(|o| o.access >= Access::Comment);
    if !may {
        return vec![thread];
    }
    let field = TextFieldProps::new("drive-comment-field", W::AddComment.text(l))
        .placeholder(W::AddComment.text(l))
        .labelless()
        .view_with(t, &state.commenting, commenting::<P>, |input| {
            input.on_submit(move |port: &mut P, _| send(port, DriveIntent::SendComment))
        });
    let post = props(
        ("drive-comment-post", W::Post.text(l), ButtonKind::Primary),
        None,
        size,
    )
    .busy(open.sending)
    .disabled(open.sending || state.commenting.text.trim().is_empty())
    .view(t, press(send, DriveIntent::SendComment));
    let compose = row()
        .key("drive-comment-compose")
        .w_full()
        .gap(s.xs)
        .center_y()
        .child(el().grow(1.0).shrink().min_w(s.none).child(field))
        .child(held(t, size, post));
    vec![thread, compose]
}

fn revision<P: DrivePort + 'static>(
    t: &Tokens,
    locale: Locale,
    held_revision: &Revision,
    (latest, restores): (bool, bool),
    cx: Cx<P>,
) -> El {
    let (size, _) = cx;
    let s = &t.layout.space;
    let author = if held_revision.by_agent {
        W::ByAgent.say(locale, &[("name", &held_revision.author)])
    } else {
        held_revision.author.clone()
    };
    let by = byline(locale, &author, held_revision.at);
    let id = &held_revision.id;
    let view = if latest { None } else { Some(id.clone()) };
    let mut actions = row().gap(s.xs).child(act(
        t,
        (
            &format!("drive-revision-open-{id}"),
            W::Open.text(locale),
            ButtonKind::Ghost,
        ),
        None,
        cx,
        DriveIntent::ViewRevision(view),
    ));
    if restores && !latest {
        actions = actions.child(act(
            t,
            (
                &format!("drive-revision-restore-{id}"),
                W::Restore.text(locale),
                ButtonKind::Ghost,
            ),
            None,
            cx,
            DriveIntent::AskRestoreRevision(id.clone()),
        ));
    }
    let mut copy = col()
        .grow(1.0)
        .shrink()
        .min_w(s.none)
        .child(typography::body(t, size, by.clone()).wrap().a11y_hidden());
    if let Some(message) = &held_revision.message {
        copy = copy.child(
            typography::caption(t, size, message.clone())
                .wrap()
                .a11y_hidden(),
        );
    }
    row()
        .key(format!("drive-revision-{id}"))
        .role("listitem")
        .label(by)
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(copy)
        .child(actions)
}

pub(super) fn revisions<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    open: &Reader,
    cx: Cx<P>,
) -> Vec<El> {
    let l = state.locale;
    if let Some(problem) = open.revisions_failed {
        return vec![failure(
            t,
            ("drive-revisions-failed", W::ListFailed),
            problem,
            l,
            cx,
            None,
        )];
    }
    let Some(all) = &open.revisions else {
        return vec![skeleton_list(
            t,
            "drive-revisions-loading",
            W::Revisions.text(l),
            RowKind::Tall,
            PANEL_ROWS,
        )];
    };
    if all.is_empty() {
        return vec![
            typography::meta(t, cx.0, W::NoRevisions.text(l)).key("drive-revisions-empty"),
        ];
    }
    let restores = open
        .opened
        .as_ref()
        .is_some_and(|o| o.access >= Access::Edit);
    vec![
        col()
            .key("drive-revisions-list")
            .role("list")
            .label(W::Revisions.text(l))
            .w_full()
            .gap(t.layout.space.xs)
            .children(
                all.iter().enumerate().map(|(at, held_revision)| {
                    revision(t, l, held_revision, (at == 0, restores), cx)
                }),
            ),
    ]
}
