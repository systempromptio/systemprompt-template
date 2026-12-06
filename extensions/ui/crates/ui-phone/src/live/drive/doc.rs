//! The open document: what it is and its comments, its body as its kind
//! reads, a comment added or settled, and its revisions listed and restored.

use std::sync::Arc;

use systemprompt_identifiers::{DocumentCommentId, DocumentRevisionId};
use systemprompt_mobile::{ContentFormat, DocumentView, MobileError, PageView};
use systemprompt_models::documents::client::CommentRequest;
use systemprompt_ui_sections::drive::model::{DocKind, Reading, RenderedPage};
use systemprompt_ui_sections::drive::{
    DriveAnswer, DriveAsked, DriveBody, DriveProblem, DriveRequest,
};
use systemprompt_ui_sections::row::RowRef;

use super::{Heard, Inner, document, documents, id, read};

fn revision(at: Option<&RowRef>) -> Result<Option<DocumentRevisionId>, MobileError> {
    at.map(|at| id(DocumentRevisionId::try_new(at.as_str())))
        .transpose()
}

fn refused(asked: DriveAsked, problem: DriveProblem) -> Vec<DriveAnswer> {
    vec![DriveAnswer::Refused { asked, problem }]
}

// Why: the view of the document asked about; another document's view, or
// none, means the document was closed since.
fn viewed(inner: &Inner, at: &RowRef) -> Result<Arc<DocumentView>, MobileError> {
    let held = inner.surfaces().drive.view.clone();
    held.filter(|view| view.state().id.as_str() == at.as_str())
        .ok_or(MobileError::NotFound)
}

async fn open(inner: &Arc<Inner>, at: RowRef) -> Heard {
    let view = documents(inner)?.open(document(&at)?)?;
    inner.surfaces().drive.view = Some(Arc::clone(&view));
    view.refresh().await?;
    let snapshot = view.state();
    if let Some(problem) = read::failed(&snapshot.phase) {
        return Ok(refused(DriveAsked::Open, problem));
    }
    let Some(opened) = read::opened(&snapshot) else {
        return Err(MobileError::NotFound);
    };
    Ok(vec![
        DriveAnswer::Opened(Box::new(opened)),
        DriveAnswer::Comments {
            id: at,
            comments: read::comments(&snapshot),
        },
    ])
}

fn text(bytes: Vec<u8>) -> Option<String> {
    String::from_utf8(bytes).ok()
}

async fn stored(
    inner: &Inner,
    at: &RowRef,
    format: ContentFormat,
    of: Option<&RowRef>,
) -> Result<Option<String>, MobileError> {
    let held = documents(inner)?
        .content(document(at)?, format, revision(of)?)
        .await?;
    Ok(text(held.bytes))
}

async fn body(inner: &Arc<Inner>, at: RowRef, kind: DocKind, of: Option<RowRef>) -> Heard {
    let of = of.as_ref();
    let body = match kind.reading() {
        Reading::Unreadable => DriveBody::Unreadable,
        Reading::Markdown => stored(inner, &at, ContentFormat::Stored, of).await?.map_or(
            DriveBody::Failed(DriveProblem::NotText),
            DriveBody::Markdown,
        ),
        Reading::Text => stored(inner, &at, ContentFormat::Stored, of)
            .await?
            .map_or(DriveBody::Failed(DriveProblem::NotText), DriveBody::Text),
        Reading::Page => {
            let page = documents(inner)?
                .page(document(&at)?, PageView::Rendered, revision(of)?)
                .await?;
            DriveBody::Page(RenderedPage {
                html: page.html,
                policy: page.content_security_policy,
            })
        },
    };
    Ok(vec![DriveAnswer::Body { id: at, body }])
}

pub(super) async fn converted(inner: &Arc<Inner>, at: RowRef, of: Option<RowRef>) -> Heard {
    let body = stored(inner, &at, ContentFormat::Markdown, of.as_ref())
        .await?
        .map_or(
            DriveBody::Failed(DriveProblem::NotText),
            DriveBody::Markdown,
        );
    Ok(vec![DriveAnswer::Body { id: at, body }])
}

async fn comment(inner: &Arc<Inner>, at: RowRef, body: String) -> Heard {
    let view = viewed(inner, &at)?;
    view.comment(CommentRequest {
        body,
        anchor: None,
        parent_id: None,
        mention_options: Vec::new(),
    })
    .await?;
    let snapshot = view.state();
    if let Some(fault) = &snapshot.comment_fault {
        let error = MobileError::Faulted {
            fault: fault.clone(),
        };
        return Ok(refused(DriveAsked::Comment, read::problem(&error)));
    }
    Ok(vec![
        DriveAnswer::Commented,
        DriveAnswer::Comments {
            id: at,
            comments: read::comments(&snapshot),
        },
    ])
}

async fn settle(inner: &Arc<Inner>, at: RowRef, comment: &RowRef, reopen: bool) -> Heard {
    let view = viewed(inner, &at)?;
    let comment = id(DocumentCommentId::try_new(comment.as_str()))?;
    if reopen {
        view.reopen_comment(comment).await?;
    } else {
        view.resolve_comment(comment).await?;
    }
    let snapshot = view.state();
    if let Some(held) = &snapshot.settle_fault {
        let error = MobileError::Faulted {
            fault: held.fault.clone(),
        };
        return Ok(refused(DriveAsked::Settle, read::problem(&error)));
    }
    Ok(vec![DriveAnswer::Comments {
        id: at,
        comments: read::comments(&snapshot),
    }])
}

pub(super) async fn ask(inner: &Arc<Inner>, request: DriveRequest) -> Heard {
    match request {
        DriveRequest::Open(at) => open(inner, at).await,
        DriveRequest::Body { id, kind, revision } => body(inner, id, kind, revision).await,
        DriveRequest::Comment { id, body, .. } => comment(inner, id, body).await,
        DriveRequest::SettleComment {
            id,
            comment,
            reopen,
        } => settle(inner, id, &comment, reopen).await,
        DriveRequest::Revisions(at) => {
            let all = documents(inner)?.revisions(document(&at)?).await?;
            let people = viewed(inner, &at)
                .map(|view| view.state().people)
                .unwrap_or_default();
            Ok(vec![DriveAnswer::Revisions {
                id: at,
                revisions: read::revisions(&all, &people),
            }])
        },
        DriveRequest::RestoreRevision {
            id: at,
            revision: to,
            head,
        } => {
            let to = id(DocumentRevisionId::try_new(to.as_str()))?;
            let restored = documents(inner)?
                .restore_revision(document(&at)?, to, revision(head.as_ref())?)
                .await?;
            Ok(vec![DriveAnswer::RevisionRestored {
                id: at,
                proposed: restored.proposed,
            }])
        },
        _ => Ok(Vec::new()),
    }
}
