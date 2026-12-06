//! The conversation's kept list: the documents the instance lists for the
//! conversation's context, read as stored; a document whose content holds no
//! artifact island is not an artifact and is skipped. A document with a
//! binding or actions has its manifest and the viewer's permissions read
//! beside it through the fork's broker.

use std::sync::Arc;

use systemprompt_artifact_wire::decode_html;
use systemprompt_identifiers::{ContextId, DocumentId};
use systemprompt_mobile::{ContentFormat, DocumentScope, Documents, MobileError};
use systemprompt_mobile_app::artifacts::LiveBroker;

use super::super::Inner;
use super::super::act::surface;
use super::{Found, broker};

const HTML: &str = "html";

// Why: a listing of its own, so the Drive page's listing never moves under it.
async fn documents_of(docs: &Documents, context: ContextId) -> Result<Vec<String>, MobileError> {
    let list = docs.list()?;
    list.show(Some(DocumentScope::Conversation {
        context_id: context,
    }))
    .await?;
    Ok(list
        .state()
        .documents
        .into_iter()
        .filter(|d| d.format == HTML)
        .map(|d| d.id.as_str().to_owned())
        .collect())
}

async fn live_side(broker: Option<&LiveBroker>, found: &mut Found) {
    let Some(broker) = broker else {
        return;
    };
    // Why: discard-ok: an unread manifest leaves the source Unknown, which the
    // block says; the kept body still draws.
    if let Ok(view) = broker.manifest(&found.document).await {
        found.live.0 = serde_json::from_value(view).ok();
    }
    // Why: discard-ok: unread permissions leave the consent Unknown.
    if let Ok(permissions) = broker.permissions(&found.document).await {
        found.live.1 = serde_json::from_value(permissions).ok();
    }
}

async fn one(docs: &Documents, broker: Option<&LiveBroker>, document: String) -> Option<Found> {
    let id = DocumentId::try_new(document.as_str()).ok()?;
    let read = docs.content(id, ContentFormat::Stored, None).await.ok()?;
    let html = String::from_utf8(read.bytes).ok()?;
    let island = decode_html(&html).ok()?;
    let live = island.binding.is_some() || !island.actions.is_empty();
    let mut found = Found {
        document,
        revision: read.revision,
        island,
        live: (None, None),
    };
    if live {
        live_side(broker, &mut found).await;
    }
    Some(found)
}

pub(super) async fn list(
    inner: &Arc<Inner>,
    context: ContextId,
) -> Result<Vec<Found>, MobileError> {
    let docs = surface(inner, |s| s.documents.as_ref())?;
    let broker = broker(inner).ok();
    let mut found = Vec::new();
    for document in documents_of(&docs, context).await? {
        if let Some(item) = one(&docs, broker.as_ref(), document).await {
            found.push(item);
        }
    }
    Ok(found)
}
