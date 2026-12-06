//! The live-page tools seam as the window reaches it: the viewer's
//! permissions, a consent decision and one tool call, each one future, so the
//! HTTP client and the test fake answer alike.

use std::future::Future;
use std::pin::Pin;

// JSON: MCP-protocol boundary, a tool's result is schema-less.
use serde_json::Value;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::live_pages::{
    ApprovalGrant, ApproveRequest, CallRequest, DecideRequest, LivePagePermissions, PublishRequest,
    Published,
};

use super::{LiveCall, LiveHeard};

pub(crate) type CallAnswer = Value;

pub(crate) type SeamFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, LiveProblem>> + Send + 'a>>;

/// Why a live-page call did not go through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LiveProblem {
    #[error("no instance is signed in")]
    SignedOut,
    #[error("the instance could not be reached")]
    Offline,
    #[error("the instance refused the call")]
    Refused,
    #[error("the call waits on the viewer's approval")]
    ApprovalRequired,
    #[error("the page changed since it was loaded")]
    Conflict,
    #[error("the instance answered something unexpected")]
    Failed,
}

pub(crate) trait LivePageSeam: Send + Sync {
    fn permissions(&self, document: &DocumentId) -> SeamFuture<'_, LivePagePermissions>;

    fn decide(
        &self,
        document: &DocumentId,
        decide: DecideRequest,
    ) -> SeamFuture<'_, LivePagePermissions>;

    fn call(&self, document: &DocumentId, request: CallRequest) -> SeamFuture<'_, CallAnswer>;

    fn revoke(&self, document: &DocumentId, scope: &str) -> SeamFuture<'_, LivePagePermissions>;

    fn approve(
        &self,
        _document: &DocumentId,
        _approve: ApproveRequest,
    ) -> SeamFuture<'_, ApprovalGrant> {
        Box::pin(async { Err(LiveProblem::Failed) })
    }

    fn publish(
        &self,
        _document: &DocumentId,
        _publish: PublishRequest,
    ) -> SeamFuture<'_, Published> {
        Box::pin(async { Err(LiveProblem::Failed) })
    }
}

// Why: the scope that covers every server a page declares.
const ALL: &str = "mcp";

pub(crate) async fn carry(seam: &dyn LivePageSeam, call: LiveCall) -> LiveHeard {
    match call {
        LiveCall::Permissions(document) => LiveHeard::Permissions {
            result: seam.permissions(&document).await.map(Box::new),
            document,
        },
        LiveCall::Decide { document, decision } => {
            let decide = DecideRequest {
                scope: ALL.to_owned(),
                decision,
            };
            LiveHeard::Decided {
                result: seam.decide(&document, decide).await.map(Box::new),
                document,
            }
        },
        LiveCall::Call {
            document,
            frame,
            request,
        } => LiveHeard::Called {
            result: seam.call(&document, *request).await,
            document,
            frame,
        },
        LiveCall::Revoke { document, scope } => LiveHeard::Decided {
            result: seam.revoke(&document, &scope).await.map(Box::new),
            document,
        },
        // Why: a page's source is read through the Drive's client, not this
        // seam (run.rs); a seam asked for it has none to give.
        LiveCall::Source(document) => LiveHeard::Source {
            document,
            result: Err(LiveProblem::Failed),
        },
        LiveCall::Approve {
            document,
            frame,
            request,
        } => {
            let approve = ApproveRequest {
                server: request.server,
                tool: request.tool,
                input: request.input,
            };
            LiveHeard::Approved {
                result: seam
                    .approve(&document, approve)
                    .await
                    .map(|grant| grant.approval),
                document,
                frame,
            }
        },
        LiveCall::Publish {
            document,
            id,
            html,
            base,
        } => {
            let publish = PublishRequest {
                html,
                base_revision: base,
            };
            LiveHeard::Published {
                result: seam
                    .publish(&document, publish)
                    .await
                    .map(|done| done.version.to_string()),
                document,
                id,
            }
        },
    }
}
