//! The person's own Cloud credentials: listed and deleted through the farm's
//! tools, saved through a one-time upload link.
//!
//! The value never travels as a tool argument (Governance keeps every
//! argument): one tool call asks for an upload link for a kind and a name,
//! and the value goes in one `PUT` straight to that link.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use systemprompt::routines::credentials::{
    CredentialField, CredentialProblem, MANAGED_NAME, MANAGED_TYPE, SecretValue,
    credential_problems,
};
use systemprompt::routines::model::{RoutineCredential, RoutineCredentialKind};
use url::Url;

use super::client::FarmClient;
use super::error::FarmError;

const UPLOAD_TIMEOUT: Duration = Duration::from_secs(30);
const LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

#[derive(Serialize)]
struct NameArgs<'a> {
    name: &'a str,
}

#[derive(Serialize)]
struct UploadArgs<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    name: &'a str,
}

#[derive(Deserialize)]
struct CredentialItems {
    items: Vec<CredentialItem>,
}

#[derive(Deserialize)]
struct CredentialItem {
    name: String,
    #[serde(rename = "type")]
    kind: String,
}

/// The one-time link a credential's value is put to, as the farm answers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialTicket {
    pub upload_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

impl CredentialTicket {
    pub fn target(&self) -> Option<Url> {
        if self.method.as_deref().is_some_and(|method| method != "PUT") {
            return None;
        }
        let url = Url::parse(&self.upload_url).ok()?;
        let plain = url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none();
        let host = url.host_str().unwrap_or_default();
        let secure =
            url.scheme() == "https" || (url.scheme() == "http" && LOOPBACK.contains(&host));
        let mut segments = url.path_segments()?.collect::<Vec<_>>();
        let last = segments.pop().filter(|segment| !segment.is_empty());
        let shaped = last.is_some() && segments.last() == Some(&"credential-uploads");
        (plain && secure && shaped).then_some(url)
    }
}

/// A credential to save: its kind, name and value, and whether replacing one of
/// that name was confirmed.
#[derive(Debug, Clone)]
pub struct CredentialSave {
    pub kind: RoutineCredentialKind,
    pub name: String,
    pub value: SecretValue,
    pub replace: bool,
}

/// Why a credential was not saved or removed.
#[derive(Debug, thiserror::Error)]
pub enum CredentialSaveError {
    #[error("the name is kept for the Cloud access")]
    Reserved,
    #[error("some fields need attention")]
    Invalid(BTreeMap<CredentialField, CredentialProblem>),
    #[error("a credential with this name is of another kind")]
    OtherKind,
    #[error("a credential with this name already exists")]
    Taken,
    #[error("the farm gave an upload link this client does not follow")]
    Link,
    #[error("the upload did not reach Cloud")]
    Unreachable(#[source] reqwest::Error),
    #[error("Cloud did not accept this credential")]
    Rejected,
    #[error("Cloud did not save the credential (HTTP {0})")]
    Failed(u16),
    #[error(transparent)]
    Farm(#[from] FarmError),
}

impl FarmClient {
    pub async fn list_credentials(&self) -> Result<Vec<RoutineCredential>, FarmError> {
        let listed: CredentialItems = self
            .call("farm_list_credentials", &BTreeMap::<String, String>::new())
            .await?;
        Ok(listed
            .items
            .into_iter()
            .map(|item| RoutineCredential {
                cloud: item.kind == MANAGED_TYPE,
                name: item.name,
                kind: item.kind,
            })
            .collect())
    }

    pub async fn delete_credential(&self, name: &str) -> Result<(), CredentialSaveError> {
        if name == MANAGED_NAME {
            return Err(CredentialSaveError::Reserved);
        }
        Ok(self
            .call_unit("farm_delete_credential", &NameArgs { name })
            .await?)
    }

    pub async fn credential_ticket(
        &self,
        kind: RoutineCredentialKind,
        name: &str,
    ) -> Result<CredentialTicket, FarmError> {
        let args = UploadArgs {
            kind: kind.as_str(),
            name,
        };
        self.call("farm_request_credential_upload", &args).await
    }

    pub async fn save_credential(
        &self,
        http: &reqwest::Client,
        save: &CredentialSave,
    ) -> Result<(), CredentialSaveError> {
        let link = self.credential_link(save).await?;
        upload_credential(http, link, &save.value).await
    }

    pub async fn credential_link(&self, save: &CredentialSave) -> Result<Url, CredentialSaveError> {
        if save.name == MANAGED_NAME {
            return Err(CredentialSaveError::Reserved);
        }
        let problems = credential_problems(save.kind, &save.name, &save.value);
        if !problems.is_empty() {
            return Err(CredentialSaveError::Invalid(problems));
        }
        let saved = self.list_credentials().await?;
        if let Some(existing) = saved.iter().find(|item| item.name == save.name) {
            if existing.kind != save.kind.as_str() {
                return Err(CredentialSaveError::OtherKind);
            }
            if !save.replace {
                return Err(CredentialSaveError::Taken);
            }
        }
        let ticket = self.credential_ticket(save.kind, &save.name).await?;
        ticket.target().ok_or(CredentialSaveError::Link)
    }
}

pub async fn upload_credential(
    http: &reqwest::Client,
    link: Url,
    value: &SecretValue,
) -> Result<(), CredentialSaveError> {
    let response = http
        .put(link)
        .timeout(UPLOAD_TIMEOUT)
        .body(value.expose().to_owned())
        .send()
        .await
        .map_err(|error| CredentialSaveError::Unreachable(error.without_url()))?;
    let status = response.status().as_u16();
    match status {
        200..=299 => Ok(()),
        422 => Err(CredentialSaveError::Rejected),
        _ => Err(CredentialSaveError::Failed(status)),
    }
}
