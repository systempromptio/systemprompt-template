//! The live-page tools seam as the window reaches it: the viewer's
//! permissions, a consent decision and one tool call, each one future, so the
//! HTTP client and the test fake answer alike.

use std::future::Future;
use std::pin::Pin;

// JSON: MCP-protocol boundary, a tool's result is schema-less.
use serde_json::Value;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::live_pages::{CallRequest, DecideRequest, LivePagePermissions};

use super::{LiveCall, LiveHeard};

/// A tool's answer as the instance relays it.
pub(crate) type CallAnswer = Value;

/// One seam call under way.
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
    #[error("the instance answered something unexpected")]
    Failed,
}

/// The routes a live page uses, as the signed-in viewer.
pub(crate) trait LivePageSeam: Send + Sync {
    fn permissions(&self, document: &DocumentId) -> SeamFuture<'_, LivePagePermissions>;

    fn decide(
        &self,
        document: &DocumentId,
        decide: DecideRequest,
    ) -> SeamFuture<'_, LivePagePermissions>;

    fn call(&self, document: &DocumentId, request: CallRequest) -> SeamFuture<'_, CallAnswer>;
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
    }
}
