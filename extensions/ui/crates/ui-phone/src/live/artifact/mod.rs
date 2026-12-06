//! The Artifacts section's requests carried out over the client's documents
//! and the fork's live-page broker.
//!
//! [`run`] takes one call, makes it, and sends what the instance answered
//! back to the UI thread as [`ArtifactNews`]: a section answer, or what a
//! listing or a live read found, which the state turns into answers beside
//! the islands it keeps. Every call carries plain text, so an intent stays
//! comparable; the broker is made again for each call, so a revoked session
//! is refused rather than reused.

mod convert;
mod convert_back;
mod list;
mod live;
pub(crate) mod source;
mod write;

use std::sync::Arc;

use systemprompt_artifact_wire::KeptArtifact;
use systemprompt_identifiers::ContextId;
use systemprompt_mobile_app::artifacts::{LiveBroker, LiveFault};
use systemprompt_models::documents::live_pages::{LivePageManifestView, LivePagePermissions};
use systemprompt_ui_sections::artifact::{ArtifactAnswer, LiveRefusal};
use systemprompt_ui_sections::row::RowRef;

pub use convert::wire_body;
pub use convert_back::to_wire;

use super::{Inner, Update};
use crate::state::artifact::ArtifactPhoneSay;

pub const DOC_ROW: &str = "doc:";

#[must_use]
pub fn doc_row(document: &str) -> RowRef {
    RowRef(format!("{DOC_ROW}{document}"))
}

/// One call for the Artifacts section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactCall {
    List(ContextId),
    // Why: the page as written, over the revision it was read at.
    Write {
        id: RowRef,
        document: String,
        base: String,
        html: String,
        context: Option<String>,
    },
    // Why: the manifest the island derives, as JSON text.
    Declare {
        id: RowRef,
        document: String,
        capabilities: String,
        context: Option<String>,
    },
    Consent {
        id: RowRef,
        document: String,
        server: String,
        allow: bool,
        context: Option<String>,
    },
    // Why: the island's binding as JSON text, projected over the result.
    Refresh {
        id: RowRef,
        document: String,
        binding: String,
        context: Option<String>,
    },
    // Why: a refresh on its own: the no-approval call only.
    AutoRefresh {
        id: RowRef,
        document: String,
        binding: String,
        context: Option<String>,
    },
    // Why: exactly the input the approval sheet showed, as JSON text.
    Run {
        id: RowRef,
        document: String,
        action: String,
        server: String,
        tool: String,
        input: String,
        context: Option<String>,
    },
}

/// A kept document the listing found, with its live side when it has one.
#[derive(Debug, Clone)]
pub struct Found {
    pub document: String,
    pub revision: Option<String>,
    pub island: KeptArtifact,
    // Why: the manifest and the viewer's permissions, read when the island
    // has a live side.
    pub live: (Option<LivePageManifestView>, Option<LivePagePermissions>),
    pub unread: Option<LiveRefusal>,
}

/// What an Artifacts call heard back, on its way to the UI thread.
#[derive(Debug, Clone)]
pub enum ArtifactNews {
    Answer(ArtifactAnswer),
    Listed {
        conversation: RowRef,
        found: Vec<Found>,
    },
    // Why: the manifest read again after a declare landed.
    Read {
        id: RowRef,
        document: String,
        view: Box<LivePageManifestView>,
        permissions: Option<Box<LivePagePermissions>>,
    },
    // Why: a write landed as this revision; the state installs the island
    // it held for the write.
    Written {
        id: RowRef,
        document: String,
        revision: String,
    },
    // Why: a reason only the phone words (a write core takes for an app's,
    // an ended sign-in, a conversation the instance does not know).
    Said(ArtifactPhoneSay),
}

fn tell(inner: &Inner, news: ArtifactNews) {
    inner.push(Update::Artifacts(Box::new(news)));
}

pub(crate) fn answer(inner: &Inner, answer: ArtifactAnswer) {
    tell(inner, ArtifactNews::Answer(answer));
}

pub(crate) fn broker(inner: &Inner) -> Result<LiveBroker, LiveFault> {
    LiveBroker::signed_in(&inner.app)
}

#[must_use]
pub(crate) fn refusal(fault: &LiveFault) -> LiveRefusal {
    match fault {
        LiveFault::Code(code) => source::code(code),
        LiveFault::Offline => LiveRefusal::Offline,
        LiveFault::Failed => LiveRefusal::Failed,
        LiveFault::NotSignedIn => LiveRefusal::Withheld,
        LiveFault::ToolError => LiveRefusal::ToolError,
        LiveFault::NoContext => LiveRefusal::NoContext,
    }
}

pub(crate) async fn run(inner: &Arc<Inner>, call: ArtifactCall) {
    match call {
        ArtifactCall::List(context) => list::listed(inner, context).await,
        ArtifactCall::Write {
            id,
            document,
            base,
            html,
            context,
        } => write::write(inner, (id, document), base, html, context).await,
        call => live::run(inner, call).await,
    }
}

pub(crate) fn heard_read(
    inner: &Inner,
    id: RowRef,
    document: String,
    found: (LivePageManifestView, Option<LivePagePermissions>),
) {
    let (view, permissions) = found;
    tell(
        inner,
        ArtifactNews::Read {
            id,
            document,
            view: Box::new(view),
            permissions: permissions.map(Box::new),
        },
    );
}

pub(crate) fn said(inner: &Inner, said: ArtifactPhoneSay) {
    tell(inner, ArtifactNews::Said(said));
}

pub(crate) fn heard_written(inner: &Inner, id: RowRef, document: String, revision: String) {
    tell(
        inner,
        ArtifactNews::Written {
            id,
            document,
            revision,
        },
    );
}
