//! The window's [`KeptSeam`]: the signed-in person's Drive client for folders,
//! imports, listings and reads, and the broker holding two named bearers: the
//! desktop account's bridge session for the live-page routes and the chat's
//! context, and the person's `ui` session for the raw content write.

use std::time::Duration;

// JSON: MCP-protocol boundary, a tool's input and result are schema-less.
use serde_json::Value;
use systemprompt_device::client::Freshness;
use systemprompt_drive::client::{ContentFormat, DriveClient, ImportFile, ListQuery};
use systemprompt_identifiers::{ContextId, DocumentFolderId, DocumentId};
use systemprompt_models::documents::client::{CreateFolderRequest, DriveScope};
use systemprompt_models::documents::live_pages::{
    Capabilities, LivePageCode, LivePageManifestView, LivePagePermissions,
};
use systemprompt_traits::CancellationToken;
use url::Url;

use super::super::super::services::Services;
use super::broker::{Broker, PutFault, Refusal};
use super::seam::{Fut, KeptSeam, On};

const TOKEN_MARGIN: Duration = Duration::from_secs(60);
const HTML: &str = "html";
const MIME: &str = "text/html";
const MESSAGE: &str = "Kept from a conversation";

pub(crate) struct Wire {
    pub drive: DriveClient,
    pub broker: Broker,
}

pub(super) async fn wire(s: &Services) -> Result<Wire, Refusal> {
    let accounts = &s.accounts;
    let account = accounts.active_id().ok_or(Refusal::Withheld)?;
    let url = accounts
        .snapshot()
        .active_account()
        .map(|a| a.url.clone())
        .ok_or(Refusal::Withheld)?;
    let jwt = accounts
        .credentials(&account)
        .jwt(Freshness::ValidFor(TOKEN_MARGIN))
        .await
        .map_err(|_expired| Refusal::Code(LivePageCode::Reauth))?;
    let mut base = Url::parse(&url).map_err(|_bad| Refusal::Failed)?;
    if !base.path().ends_with('/') {
        let path = format!("{}/", base.path());
        base.set_path(&path);
    }
    let drive = s
        .person
        .client(&s.drive)
        .map_err(|_withheld| Refusal::Withheld)?;
    let person_bearer = s.person.bearer(TOKEN_MARGIN).await;
    Ok(Wire {
        drive,
        broker: Broker {
            api: base,
            bridge_bearer: jwt.expose().to_owned(),
            person_bearer,
            http: s.http.reqwest().clone(),
        },
    })
}

fn failed<T>(_error: systemprompt_drive::error::DriveError) -> Result<T, Refusal> {
    Err(Refusal::Failed)
}

impl KeptSeam for Wire {
    fn folders(&self, parent: Option<String>) -> Fut<'_, Result<Vec<(String, String)>, Refusal>> {
        Box::pin(async move {
            let parent = parent.map(DocumentFolderId::new);
            match self.drive.folders(parent.as_ref()).await {
                Ok(found) => Ok(found
                    .into_iter()
                    .filter(|f| f.parent_id == parent)
                    .map(|f| (f.id.as_str().to_owned(), f.name))
                    .collect()),
                Err(e) => failed(e),
            }
        })
    }

    fn create_folder(
        &self,
        name: String,
        parent: Option<String>,
    ) -> Fut<'_, Result<String, Refusal>> {
        Box::pin(async move {
            let request = CreateFolderRequest {
                name,
                parent_id: parent.map(DocumentFolderId::new),
            };
            match self.drive.create_folder(&request).await {
                Ok(folder) => Ok(folder.id.as_str().to_owned()),
                Err(e) => failed(e),
            }
        })
    }

    fn create_context(&self, name: String) -> Fut<'_, Result<String, Refusal>> {
        Box::pin(async move { self.broker.create_context(&name).await })
    }

    fn import_html(
        &self,
        name: String,
        html: String,
        folder: String,
        context: Option<String>,
    ) -> Fut<'_, Result<(String, String), Refusal>> {
        Box::pin(async move {
            let file = ImportFile {
                name,
                bytes: html.into_bytes().into(),
                mime: Some(MIME.to_owned()),
                folder_id: Some(DocumentFolderId::new(folder)),
                message: Some(MESSAGE.to_owned()),
                context_id: context.and_then(|c| ContextId::try_new(c).ok()),
            };
            let quiet = |_progress: systemprompt_drive::UploadProgress| {};
            match self
                .drive
                .import_file(file, &quiet, &CancellationToken::new())
                .await
            {
                Ok(created) => Ok((
                    created.document.id.as_str().to_owned(),
                    created.revision.id.as_str().to_owned(),
                )),
                Err(e) => failed(e),
            }
        })
    }

    fn list_context(&self, context: String) -> Fut<'_, Result<Vec<String>, Refusal>> {
        Box::pin(async move {
            let context = ContextId::try_new(context).map_err(|_bad| Refusal::Failed)?;
            let query = ListQuery {
                scope: DriveScope::Context(context),
                ..ListQuery::default()
            };
            match self.drive.list_documents(&query).await {
                Ok(listing) => Ok(listing
                    .documents
                    .into_iter()
                    .filter(|d| d.format == HTML)
                    .map(|d| d.id.as_str().to_owned())
                    .collect()),
                Err(e) => failed(e),
            }
        })
    }

    fn read_html(&self, document: String) -> Fut<'_, Result<(String, Option<String>), Refusal>> {
        Box::pin(async move {
            let id = DocumentId::new(document);
            match self.drive.content(&id, ContentFormat::Stored, None).await {
                Ok(read) => Ok((
                    String::from_utf8_lossy(&read.bytes).into_owned(),
                    read.revision,
                )),
                Err(e) => failed(e),
            }
        })
    }

    fn put_content(
        &self,
        document: String,
        base: String,
        html: String,
        context: Option<String>,
    ) -> Fut<'_, Result<String, PutFault>> {
        Box::pin(async move {
            self.broker
                .put_content(&document, &base, &html, context.as_deref())
                .await
        })
    }

    fn manifest(&self, on: On) -> Fut<'_, Result<LivePageManifestView, Refusal>> {
        Box::pin(async move {
            self.broker
                .manifest(&on.document, on.context.as_deref())
                .await
        })
    }

    fn declare(
        &self,
        on: On,
        capabilities: Capabilities,
    ) -> Fut<'_, Result<LivePageManifestView, Refusal>> {
        Box::pin(async move {
            self.broker
                .declare(&on.document, &capabilities, on.context.as_deref())
                .await
        })
    }

    fn permissions(&self, on: On) -> Fut<'_, Result<LivePagePermissions, Refusal>> {
        Box::pin(async move {
            self.broker
                .permissions(&on.document, on.context.as_deref())
                .await
        })
    }

    fn decide(
        &self,
        on: On,
        server: String,
        allow: bool,
    ) -> Fut<'_, Result<LivePagePermissions, Refusal>> {
        Box::pin(async move {
            self.broker
                .decide(&on.document, (&server, allow), on.context.as_deref())
                .await
        })
    }

    // JSON: an MCP tool's input and result are free-form JSON.
    fn call(
        &self,
        on: On,
        server: String,
        tool: String,
        input: Value,
    ) -> Fut<'_, Result<Value, Refusal>> {
        Box::pin(async move {
            self.broker
                .call(&on.document, (&server, &tool, input), on.context.as_deref())
                .await
        })
    }

    // JSON: an MCP tool's input and result are free-form JSON.
    fn approve_and_call(
        &self,
        on: On,
        server: String,
        tool: String,
        input: Value,
    ) -> Fut<'_, Result<Value, Refusal>> {
        Box::pin(async move {
            self.broker
                .approve_and_call(&on.document, (&server, &tool, input), on.context.as_deref())
                .await
        })
    }
}
