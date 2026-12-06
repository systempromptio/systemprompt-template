//! The live-page seam over HTTP: the instance's live-page routes under the
//! document routes, called as the signed-in viewer with a bearer token.

use serde::Serialize;
use serde::de::DeserializeOwned;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::live_pages::{
    ApprovalGrant, ApproveRequest, CallRequest, DecideRequest, LivePagePermissions, PublishRequest,
    Published,
};
use url::Url;

use super::seam::{CallAnswer, LivePageSeam, LiveProblem, SeamFuture};

const ROOT: &str = "api/v1/documents/live-pages/";

#[derive(Debug, Clone)]
pub(crate) struct HttpLiveSeam {
    pub base: Url,
    pub token: String,
    pub http: reqwest::Client,
}

impl HttpLiveSeam {
    fn url(&self, document: &DocumentId, tail: &str) -> Result<Url, LiveProblem> {
        self.base
            .join(&format!("{ROOT}{}/{tail}", document.as_str()))
            .map_err(|_bad| LiveProblem::Failed)
    }

    async fn answer<T: DeserializeOwned>(
        request: reqwest::RequestBuilder,
    ) -> Result<T, LiveProblem> {
        let response = request.send().await.map_err(|error| {
            tracing::debug!(%error, "the live page's instance was not reached");
            LiveProblem::Offline
        })?;
        let status = response.status();
        if status == reqwest::StatusCode::PRECONDITION_REQUIRED {
            return Err(LiveProblem::ApprovalRequired);
        }
        if status == reqwest::StatusCode::CONFLICT {
            return Err(LiveProblem::Conflict);
        }
        if status.is_client_error() {
            return Err(LiveProblem::Refused);
        }
        if !status.is_success() {
            return Err(LiveProblem::Failed);
        }
        let bytes = response.bytes().await.map_err(|error| {
            tracing::debug!(%error, "the live page's answer was cut off");
            LiveProblem::Offline
        })?;
        serde_json::from_slice(&bytes).map_err(|_undecodable| LiveProblem::Failed)
    }

    async fn get<T: DeserializeOwned>(
        &self,
        document: &DocumentId,
        tail: &str,
    ) -> Result<T, LiveProblem> {
        let url = self.url(document, tail)?;
        Self::answer(self.http.get(url).bearer_auth(&self.token)).await
    }

    async fn delete<T: DeserializeOwned>(
        &self,
        document: &DocumentId,
        tail: &str,
    ) -> Result<T, LiveProblem> {
        let url = self.url(document, tail)?;
        Self::answer(self.http.delete(url).bearer_auth(&self.token)).await
    }

    async fn post<B: Serialize + Sync, T: DeserializeOwned>(
        &self,
        document: &DocumentId,
        tail: &str,
        body: &B,
    ) -> Result<T, LiveProblem> {
        let url = self.url(document, tail)?;
        let body = serde_json::to_vec(body).map_err(|_unwritable| LiveProblem::Failed)?;
        let request = self
            .http
            .post(url)
            .bearer_auth(&self.token)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body);
        Self::answer(request).await
    }
}

impl LivePageSeam for HttpLiveSeam {
    fn permissions(&self, document: &DocumentId) -> SeamFuture<'_, LivePagePermissions> {
        let document = document.clone();
        Box::pin(async move { self.get(&document, "permissions").await })
    }

    fn decide(
        &self,
        document: &DocumentId,
        decide: DecideRequest,
    ) -> SeamFuture<'_, LivePagePermissions> {
        let document = document.clone();
        Box::pin(async move { self.post(&document, "permissions", &decide).await })
    }

    fn call(&self, document: &DocumentId, request: CallRequest) -> SeamFuture<'_, CallAnswer> {
        let document = document.clone();
        Box::pin(async move { self.post(&document, "mcp/call", &request).await })
    }

    fn revoke(&self, document: &DocumentId, scope: &str) -> SeamFuture<'_, LivePagePermissions> {
        let document = document.clone();
        let tail = format!("permissions/{scope}");
        Box::pin(async move { self.delete(&document, &tail).await })
    }

    fn approve(
        &self,
        document: &DocumentId,
        approve: ApproveRequest,
    ) -> SeamFuture<'_, ApprovalGrant> {
        let document = document.clone();
        Box::pin(async move { self.post(&document, "mcp/approve", &approve).await })
    }

    fn publish(&self, document: &DocumentId, publish: PublishRequest) -> SeamFuture<'_, Published> {
        let document = document.clone();
        Box::pin(async move { self.post(&document, "artifact/publish", &publish).await })
    }
}
