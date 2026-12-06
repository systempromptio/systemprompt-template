//! The open document: where it lives, the ways to its comments, revisions
//! and sharing, and its body as its kind reads: Markdown drawn as prose,
//! plain text in the reading face, an office document as the page the
//! instance rendered (in the host's web pane), and a plain word when there
//! is nothing to read.

use systemprompt_ui_components::button::ButtonKind;
use systemprompt_ui_components::empty_state::EmptyState;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::skeleton::Skeleton;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;
use systemprompt_ui_sections::drive::model::Access;
use systemprompt_ui_sections::drive::{DriveBody, DriveIntent, DrivePort, DriveState, Reader};

use super::kit::{act, failure, press};
use super::words::DriveWords as W;
use super::{Cx, DRIVE_NOTICE_KEY};
use crate::drive::PREVIEW_MEASURE;

pub const DRIVE_BODY_KEY: &str = "drive-document-body";
pub const DRIVE_PAGE_FRAME_KEY: &str = "drive-page-frame";

// Why: the skeleton's lines stand for the first paragraphs of a document.
const BODY_LINES: usize = 8;

fn actions<P: DrivePort + 'static>(t: &Tokens, state: &DriveState, open: &Reader, cx: Cx<P>) -> El {
    let l = state.locale;
    let comments = match open.open_comments() {
        0 => W::Comments.text(l).to_owned(),
        count => W::CommentsCount.say(l, &[("count", &count.to_string())]),
    };
    let mut bar = row()
        .key("drive-document-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .wrap()
        .child(act(
            t,
            ("drive-comments", &comments, ButtonKind::Secondary),
            None,
            cx,
            DriveIntent::ShowComments,
        ))
        .child(act(
            t,
            (
                "drive-revisions",
                W::Revisions.text(l),
                ButtonKind::Secondary,
            ),
            None,
            cx,
            DriveIntent::ShowRevisions,
        ));
    let shares = open
        .opened
        .as_ref()
        .is_some_and(|o| o.access >= Access::Share);
    if shares {
        bar = bar.child(act(
            t,
            ("drive-share", W::Share.text(l), ButtonKind::Secondary),
            None,
            cx,
            DriveIntent::AskShare(open.id.clone()),
        ));
    }
    bar
}

// Why: an earlier revision is said as one, with the ways back to the
// latest and (for someone who may edit) to make it the latest.
fn earlier<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    open: &Reader,
    cx: Cx<P>,
) -> Option<El> {
    let l = state.locale;
    let revision = open.viewing.clone()?;
    let mut bar = row()
        .key("drive-earlier-actions")
        .w_full()
        .gap(t.layout.space.xs)
        .wrap()
        .child(act(
            t,
            ("drive-latest", W::Latest.text(l), ButtonKind::Secondary),
            None,
            cx,
            DriveIntent::ViewRevision(None),
        ));
    if open
        .opened
        .as_ref()
        .is_some_and(|o| o.access >= Access::Edit)
    {
        bar = bar.child(act(
            t,
            ("drive-restore", W::Restore.text(l), ButtonKind::Primary),
            None,
            cx,
            DriveIntent::AskRestoreRevision(revision),
        ));
    }
    Some(
        col()
            .key("drive-earlier")
            .w_full()
            .gap(t.layout.space.xs)
            .child(
                InlineNotice::new("drive-earlier-note", W::Earlier.text(l))
                    .size_class(cx.0)
                    .build(t),
            )
            .child(bar),
    )
}

fn body<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    open: &Reader,
    cx: Cx<P>,
    page_frame: Option<El>,
) -> El {
    let l = state.locale;
    let (size, _) = cx;
    let whole = col()
        .key(DRIVE_BODY_KEY)
        .role("document")
        .label(open.name.clone())
        .w_full();
    // Why: prose reads at a measure; a rendered page takes the width it has.
    if matches!(open.body, DriveBody::Page(_)) {
        return whole.grow(1.0).child(page_frame.unwrap_or_else(|| {
            el().key(DRIVE_PAGE_FRAME_KEY)
                .role("document")
                .label(W::PageOf.say(l, &[("name", &open.name)]))
                .w_full()
                .grow(1.0)
        }));
    }
    let slot = whole.max_w(PREVIEW_MEASURE);
    let plain = |key: &str, words: W| EmptyState::new(key.to_owned(), words.text(l)).build(t);
    match &open.body {
        DriveBody::Loading => slot.busy(true).child(
            Skeleton::new("drive-document-lines", W::DocLoading.text(l))
                .lines(BODY_LINES)
                .build(t),
        ),
        DriveBody::Markdown(source) | DriveBody::Text(source) if source.trim().is_empty() => {
            slot.child(plain("drive-document-empty", W::EmptyDoc))
        },
        DriveBody::Markdown(source) => slot.child(
            Markdown::new("drive-document-markdown", source.clone())
                .label(open.name.clone())
                .selectable(true)
                .view(t, |_: &mut P, _| {}),
        ),
        DriveBody::Text(source) => slot.child(
            typography::mono(t, size, source.clone())
                .key("drive-document-text")
                .wrap(),
        ),
        DriveBody::Unreadable | DriveBody::Page(_) | DriveBody::Desk(_) => {
            slot.child(plain("drive-document-none", W::NoPreview))
        },
        DriveBody::Failed(problem) => slot.child(failure(
            t,
            ("drive-document-failed", W::DocFailed),
            (*problem, l),
            cx,
            Some(DriveIntent::RetryBody),
        )),
    }
}

pub(super) fn page<P: DrivePort + 'static>(
    t: &Tokens,
    state: &DriveState,
    open: &Reader,
    cx: Cx<P>,
    page_frame: Option<El>,
) -> El {
    let l = state.locale;
    let (size, send) = cx;
    let s = &t.layout.space;
    let mut page = col().key("drive-document").w_full().gap(s.md);
    let path = open.opened.as_ref().and_then(|o| o.path.clone());
    if let Some(path) = path {
        page = page.child(
            typography::meta(t, size, path)
                .key("drive-document-path")
                .px(s.md),
        );
    }
    page = page.child(actions(t, state, open, cx));
    if let Some(notice) = state.notice {
        page = page.child(
            Callout::new(
                DRIVE_NOTICE_KEY,
                CalloutTone::Warning,
                notice.title.words().text(l),
                notice.problem.text(l),
            )
            .size_class(size)
            .action(W::Dismiss.text(l), press(send, DriveIntent::DismissNotice))
            .build(t),
        );
    }
    if open.restore_proposed {
        page = page.child(
            InlineNotice::new("drive-restore-proposed", W::Proposed.text(l))
                .size_class(size)
                .build(t),
        );
    }
    page.children(earlier(t, state, open, cx))
        .child(body(t, state, open, cx, page_frame))
}
