//! The conversation's kept list: the documents the instance lists for the
//! conversation's context, read as stored; a document whose content holds no
//! artifact island is not an artifact and is skipped. A document with a
//! binding or actions has its manifest and the viewer's permissions read
//! beside it through the fork's broker, under the conversation's context. A
//! listing the instance refuses is said: a context it does not know (422
//! `unknown_context`) in the phone's words.

use std::sync::Arc;

use systemprompt_artifact_wire::decode_html;
use systemprompt_identifiers::{ContextId, DocumentId};
use systemprompt_mobile::{
    ContentFormat, DocumentScope, Documents, FeatureFault, FeaturePhase, MobileError,
};
use systemprompt_mobile_app::artifacts::LiveBroker;
use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactProblem, LiveRefusal,
};
use systemprompt_ui_sections::row::RowRef;

use super::super::Inner;
use super::super::act::surface;
use super::{ArtifactNews, Found, answer, broker, refusal, said, tell};
use crate::state::artifact::ArtifactPhoneSay;

const HTML: &str = "html";

// Why: a listing of its own, so the Drive page's listing never moves under it.
async fn documents_of(docs: &Documents, context: ContextId) -> Result<Vec<String>, MobileError> {
    let list = docs.list()?;
    list.show(Some(DocumentScope::Conversation {
        context_id: context,
    }))
    .await?;
    let state = list.state();
    if let Some(error) = faulted(&state.phase) {
        return Err(error);
    }
    Ok(state
        .documents
        .into_iter()
        .filter(|d| d.format == HTML)
        .map(|d| d.id.as_str().to_owned())
        .collect())
}

// Why: the listing answers through its state; a refusal there (422 for a
// context the person does not own) is no list, and is said.
fn faulted(phase: &FeaturePhase) -> Option<MobileError> {
    let (FeaturePhase::Error { fault } | FeaturePhase::Stale { fault, .. }) = phase else {
        return None;
    };
    Some(match fault {
        FeatureFault::Protocol {
            status: Some(status),
        } => MobileError::Refused { status: *status },
        FeatureFault::CredentialRefused => MobileError::NotSignedIn,
        other => MobileError::Faulted {
            fault: other.clone(),
        },
    })
}

async fn live_side(broker: &LiveBroker, found: &mut Found, context: &str) {
    let context = Some(context);
    let view = match broker.manifest(&found.document, context).await {
        Ok(view) => view,
        Err(fault) => {
            found.unread = Some(refusal(&fault));
            return;
        },
    };
    let Ok(view) = serde_json::from_value(view) else {
        found.unread = Some(LiveRefusal::Invalid);
        return;
    };
    found.live.0 = Some(view);
    let permissions = match broker.permissions(&found.document, context).await {
        Ok(permissions) => permissions,
        Err(fault) => {
            found.unread = Some(refusal(&fault));
            return;
        },
    };
    let Ok(permissions) = serde_json::from_value(permissions) else {
        found.unread = Some(LiveRefusal::Invalid);
        return;
    };
    found.live.1 = Some(permissions);
}

async fn one(
    docs: &Documents,
    (broker, context): (Result<&LiveBroker, LiveRefusal>, &str),
    document: String,
) -> Option<Found> {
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
        unread: None,
    };
    if live {
        match broker {
            Ok(broker) => live_side(broker, &mut found, context).await,
            Err(refusal) => found.unread = Some(refusal),
        }
    }
    Some(found)
}

pub(super) async fn list(
    inner: &Arc<Inner>,
    context: ContextId,
) -> Result<Vec<Found>, MobileError> {
    let docs = surface(inner, |s| s.documents.as_ref())?;
    let broker = broker(inner).map_err(|fault| refusal(&fault));
    let owned = context.to_string();
    let mut found = Vec::new();
    for document in documents_of(&docs, context).await? {
        if let Some(item) = one(
            &docs,
            (broker.as_ref().map_err(|refusal| *refusal), &owned),
            document,
        )
        .await
        {
            found.push(item);
        }
    }
    Ok(found)
}

// Why: 422 is core's answer to a context the signed-in person does not own
// or that does not exist; 401 means the sign-in ended.
pub(crate) const fn listing_said(error: &MobileError) -> Option<ArtifactPhoneSay> {
    match error {
        MobileError::Refused { status: 422 } => Some(ArtifactPhoneSay::UnknownContext),
        MobileError::NotSignedIn | MobileError::Refused { status: 401 } => {
            Some(ArtifactPhoneSay::SignInAgain)
        },
        _ => None,
    }
}

pub(super) async fn listed(inner: &Arc<Inner>, context: ContextId) {
    let conversation = RowRef(context.to_string());
    match list(inner, context).await {
        Ok(found) => tell(
            inner,
            ArtifactNews::Listed {
                conversation,
                found,
            },
        ),
        Err(error) => {
            answer(
                inner,
                ArtifactAnswer::Refused {
                    asked: ArtifactAsked::ReadKept,
                    problem: ArtifactProblem::Unreadable,
                },
            );
            if let Some(words) = listing_said(&error) {
                said(inner, words);
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use systemprompt_mobile::{FeatureFault, FeaturePhase, MobileError};

    use super::{faulted, listing_said};
    use crate::state::artifact::ArtifactPhoneSay;

    #[test]
    fn an_unknown_context_and_an_ended_sign_in_are_said() {
        assert_eq!(
            listing_said(&MobileError::Refused { status: 422 }),
            Some(ArtifactPhoneSay::UnknownContext)
        );
        assert_eq!(
            listing_said(&MobileError::Refused { status: 401 }),
            Some(ArtifactPhoneSay::SignInAgain)
        );
        assert_eq!(listing_said(&MobileError::Network), None);
    }

    #[test]
    fn a_listing_refused_in_its_state_is_an_error() {
        let refused = FeaturePhase::Error {
            fault: FeatureFault::Protocol { status: Some(422) },
        };
        assert_eq!(
            faulted(&refused),
            Some(MobileError::Refused { status: 422 })
        );
        assert_eq!(faulted(&FeaturePhase::Content), None);
    }
}
