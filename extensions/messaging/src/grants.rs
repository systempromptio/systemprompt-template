//! Grants conversation members read access to an attached document.
//!
//! An install member cannot hold the document store's service
//! (`DocumentService` stays sealed), so the grant goes through core's own
//! sharing route, `POST /api/v1/documents/{id}/grants`, which runs
//! `DocumentService::share` as the person attaching the document, with that
//! person's bearer. Every sharing rule (`share` access, the step-up window,
//! the grant audit log, the `document.shared` event) therefore applies
//! exactly as if they had shared it from the document itself.

use reqwest::StatusCode;
use serde::Serialize;
use systemprompt::identifiers::{DocumentId, JwtToken, UserId};

use crate::MessagingError;

#[derive(Debug, Clone)]
pub(crate) struct DocumentGrants {
    http: reqwest::Client,
    api_base: String,
}

#[derive(Debug, Serialize)]
struct ShareBody<'a> {
    subject_kind: &'static str,
    subject_value: &'a str,
    level: &'static str,
    message: &'static str,
}

impl DocumentGrants {
    pub(crate) fn new(api_internal_url: &str) -> Self {
        Self {
            http: reqwest::Client::new(),
            api_base: api_internal_url.trim_end_matches('/').to_owned(),
        }
    }

    pub(crate) async fn share_view(
        &self,
        bearer: &JwtToken,
        document: &DocumentId,
        members: &[UserId],
    ) -> Result<(), MessagingError> {
        let url = format!(
            "{}/api/v1/documents/{}/grants",
            self.api_base,
            document.as_str()
        );
        for member in members {
            let response = self
                .http
                .post(&url)
                .bearer_auth(bearer.as_str())
                .json(&ShareBody {
                    subject_kind: "user",
                    subject_value: member.as_str(),
                    level: "view",
                    message: "Shared in a conversation",
                })
                .send()
                .await?;
            match response.status() {
                status if status.is_success() => {},
                StatusCode::UNAUTHORIZED => return Err(MessagingError::StepUpRequired),
                status => {
                    return Err(MessagingError::GrantRefused {
                        document: document.clone(),
                        status: status.as_u16(),
                    });
                },
            }
        }
        Ok(())
    }
}
