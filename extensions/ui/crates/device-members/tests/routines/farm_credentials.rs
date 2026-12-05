//! The person's Cloud credentials: listed, deleted, and refused before any
//! upload when they cannot be saved.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{Map, Value, json};
use systemprompt::routines::credentials::SecretValue;
use systemprompt::routines::model::RoutineCredentialKind;
use systemprompt_device_members::routines::farm::{
    CredentialSave, CredentialSaveError, CredentialTicket, FarmArguments, FarmClient, FarmError,
    FarmTransport,
};

use super::TestResult;

#[derive(Default)]
struct Cloud {
    calls: Mutex<Vec<(&'static str, FarmArguments)>>,
    ticket: Mutex<Option<Value>>,
}

#[async_trait]
impl FarmTransport for Cloud {
    async fn call(
        &self,
        tool: &'static str,
        arguments: FarmArguments,
    ) -> Result<FarmArguments, FarmError> {
        if let Ok(mut calls) = self.calls.lock() {
            calls.push((tool, arguments));
        }
        let answer = match tool {
            "farm_list_credentials" => json!({ "items": [
                { "name": "ops-token", "type": "git_token" },
                { "name": "sp-gateway", "type": "gateway_pat" }
            ] }),
            "farm_delete_credential" => json!({}),
            "farm_request_credential_upload" => self
                .ticket
                .lock()
                .ok()
                .and_then(|ticket| ticket.clone())
                .unwrap_or_else(|| json!({})),
            _ => json!({}),
        };
        match answer {
            Value::Object(map) => Ok(map),
            _ => Ok(Map::new()),
        }
    }
}

fn client() -> (Arc<Cloud>, FarmClient) {
    let cloud = Arc::new(Cloud::default());
    let client = FarmClient::new(cloud.clone());
    (cloud, client)
}

fn save(kind: RoutineCredentialKind, name: &str, value: &str, replace: bool) -> CredentialSave {
    CredentialSave {
        kind,
        name: name.to_owned(),
        value: SecretValue::new(value.to_owned()),
        replace,
    }
}

fn tools(cloud: &Cloud) -> Vec<&'static str> {
    cloud
        .calls
        .lock()
        .map(|calls| calls.iter().map(|(tool, _)| *tool).collect())
        .unwrap_or_default()
}

#[tokio::test]
async fn the_list_marks_the_cloud_access_and_a_delete_names_the_credential() -> TestResult {
    let (cloud, client) = client();
    let listed = client.list_credentials().await?;
    assert_eq!(listed.len(), 2);
    assert!(
        listed
            .iter()
            .any(|item| item.name == "sp-gateway" && item.cloud)
    );
    assert!(
        listed
            .iter()
            .any(|item| item.name == "ops-token" && !item.cloud)
    );
    client.delete_credential("ops-token").await?;
    let reserved = client.delete_credential("sp-gateway").await;
    assert!(matches!(reserved, Err(CredentialSaveError::Reserved)));
    assert_eq!(
        tools(&cloud),
        vec!["farm_list_credentials", "farm_delete_credential"]
    );
    Ok(())
}

#[tokio::test]
async fn a_save_is_refused_before_any_upload_link_when_it_cannot_go() -> TestResult {
    let (cloud, client) = client();
    let reserved = client
        .credential_link(&save(
            RoutineCredentialKind::Generic,
            "sp-gateway",
            "secret-value",
            true,
        ))
        .await;
    assert!(matches!(reserved, Err(CredentialSaveError::Reserved)));
    let invalid = client
        .credential_link(&save(RoutineCredentialKind::Generic, "-bad", "x", true))
        .await;
    assert!(matches!(invalid, Err(CredentialSaveError::Invalid(found)) if found.len() == 2));
    let other = client
        .credential_link(&save(
            RoutineCredentialKind::Generic,
            "ops-token",
            "secret-value",
            true,
        ))
        .await;
    assert!(matches!(other, Err(CredentialSaveError::OtherKind)));
    let taken = client
        .credential_link(&save(
            RoutineCredentialKind::GitToken,
            "ops-token",
            "secret-value",
            false,
        ))
        .await;
    assert!(matches!(taken, Err(CredentialSaveError::Taken)));
    assert!(!tools(&cloud).contains(&"farm_request_credential_upload"));
    Ok(())
}

#[tokio::test]
async fn an_upload_link_off_the_upload_path_is_not_followed() -> TestResult {
    let (cloud, client) = client();
    if let Ok(mut ticket) = cloud.ticket.lock() {
        *ticket = Some(json!({ "upload_url": "https://cloud.example/elsewhere/1" }));
    }
    let refused = client
        .credential_link(&save(
            RoutineCredentialKind::GitToken,
            "ops-token",
            "secret-value",
            true,
        ))
        .await;
    assert!(matches!(refused, Err(CredentialSaveError::Link)));
    let asked = cloud
        .calls
        .lock()
        .map(|calls| {
            calls.iter().any(|(tool, args)| {
                *tool == "farm_request_credential_upload" && !args.contains_key("value")
            })
        })
        .unwrap_or_default();
    assert!(asked);
    Ok(())
}

#[test]
fn a_ticket_is_followed_only_to_a_plain_upload_link() {
    let ticket = |url: &str, method: Option<&str>| CredentialTicket {
        upload_url: url.to_owned(),
        method: method.map(str::to_owned),
    };
    assert!(
        ticket("https://cloud.example/credential-uploads/abc", None)
            .target()
            .is_some()
    );
    assert!(
        ticket("https://cloud.example/credential-uploads/abc", Some("PUT"))
            .target()
            .is_some()
    );
    assert!(
        ticket("http://localhost:8080/credential-uploads/abc", None)
            .target()
            .is_some()
    );
    assert!(
        ticket("http://cloud.example/credential-uploads/abc", None)
            .target()
            .is_none()
    );
    assert!(
        ticket("https://cloud.example/credential-uploads/abc", Some("POST"))
            .target()
            .is_none()
    );
    assert!(
        ticket("https://cloud.example/credential-uploads/abc?x=1", None)
            .target()
            .is_none()
    );
    assert!(
        ticket("https://user@cloud.example/credential-uploads/abc", None)
            .target()
            .is_none()
    );
    assert!(
        ticket("https://cloud.example/credential-uploads/", None)
            .target()
            .is_none()
    );
}
