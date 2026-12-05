//! [`FarmClient`]: the farm's run tools, typed at both ends.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::sync::Arc;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::Serialize;
use serde::de::DeserializeOwned;
use systemprompt::routines::model::RunId;

use super::error::{FarmError, FarmRefusalKind};
use super::transport::{FarmArguments, FarmTransport};
use super::wire::{
    FarmLaunch, FarmLaunched, FarmResultDocument, FarmResultLink, FarmTask, FarmTaskPage,
    FarmTaskResult, FarmTranscriptPage,
};

const TRANSCRIPT_PAGE: u32 = 200;

/// Which tasks a listing asks for: the caller's own, changed since a moment,
/// one page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskListQuery {
    pub updated_since: Option<DateTime<Utc>>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Serialize)]
struct FarmListArgs<'a> {
    owner: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    updated_since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
}

#[derive(Serialize)]
struct FarmTaskArgs<'a> {
    task_id: &'a RunId,
}

#[derive(Serialize)]
struct FarmTranscriptArgs<'a> {
    task_id: &'a RunId,
    limit: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    cursor: Option<&'a str>,
}

#[derive(Serialize)]
struct FarmAnswerArgs<'a> {
    task_id: &'a RunId,
    answer: &'a str,
    seq: u64,
}

/// One account's farm runs. Cheap to clone.
#[derive(Clone)]
pub struct FarmClient {
    transport: Arc<dyn FarmTransport>,
}

impl std::fmt::Debug for FarmClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FarmClient").finish_non_exhaustive()
    }
}

impl FarmClient {
    pub fn new(transport: Arc<dyn FarmTransport>) -> Self {
        Self { transport }
    }

    pub async fn launch(&self, launch: &FarmLaunch) -> Result<FarmLaunched, FarmError> {
        self.call("farm_launch_task", launch).await
    }

    pub async fn list_tasks(&self, query: &TaskListQuery) -> Result<FarmTaskPage, FarmError> {
        let args = FarmListArgs {
            owner: "me",
            updated_since: query
                .updated_since
                .map(|at| at.to_rfc3339_opts(SecondsFormat::Millis, true)),
            limit: query.limit,
            cursor: query.cursor.as_deref(),
        };
        self.call("farm_list_tasks", &args).await
    }

    pub async fn task(&self, task: &RunId) -> Result<FarmTask, FarmError> {
        self.call("farm_get_task", &FarmTaskArgs { task_id: task })
            .await
    }

    pub async fn transcript(
        &self,
        task: &RunId,
        cursor: Option<&str>,
    ) -> Result<FarmTranscriptPage, FarmError> {
        let args = FarmTranscriptArgs {
            task_id: task,
            limit: TRANSCRIPT_PAGE,
            cursor,
        };
        self.call("farm_get_task_transcript", &args).await
    }

    pub async fn result(&self, task: &RunId) -> Result<FarmTaskResult, FarmError> {
        self.call("farm_get_task_result", &FarmTaskArgs { task_id: task })
            .await
    }

    pub async fn cancel(&self, task: &RunId) -> Result<(), FarmError> {
        self.call_unit("farm_cancel_task", &FarmTaskArgs { task_id: task })
            .await
    }

    pub async fn answer(&self, task: &RunId, seq: u64, answer: &str) -> Result<(), FarmError> {
        let args = FarmAnswerArgs {
            task_id: task,
            answer,
            seq,
        };
        self.call_unit("farm_answer_task", &args).await
    }

    pub async fn reply(&self, parent: &FarmTask, text: &str) -> Result<FarmLaunched, FarmError> {
        if parent.phase().is_going() {
            return Err(FarmError::Refused {
                code: "task_not_terminal".to_owned(),
                kind: FarmRefusalKind::Conflict,
                field: None,
            });
        }
        let session = match (&parent.session_ref, parent.resumable) {
            (Some(session), Some(true) | None) => session.clone(),
            _ => {
                return Err(FarmError::Refused {
                    code: "session_not_found".to_owned(),
                    kind: FarmRefusalKind::Conflict,
                    field: None,
                });
            },
        };
        let (prompt, input) = match &parent.agent_id {
            Some(_) => (None, Some(text.to_owned())),
            None => (Some(text.to_owned()), None),
        };
        let launch = FarmLaunch {
            prompt,
            agent_id: parent.agent_id.clone(),
            input,
            workspace: parent.workspace.clone(),
            session_ref: Some(session),
            gateway_identity: Some("user".to_owned()),
            origin_context: parent.origin_context.clone(),
            ..FarmLaunch::default()
        };
        self.launch(&launch).await
    }

    pub async fn mark_viewed(&self, task: &RunId) -> Result<(), FarmError> {
        self.call_unit("farm_mark_task_viewed", &FarmTaskArgs { task_id: task })
            .await
    }

    pub(super) async fn call<A: Serialize + Sync, T: DeserializeOwned>(
        &self,
        tool: &'static str,
        args: &A,
    ) -> Result<T, FarmError> {
        let answer = self.transport.call(tool, arguments(args)?).await?;
        serde_json::from_value(serde_json::Value::Object(answer)).map_err(|_unreadable| {
            FarmError::Protocol {
                what: "the farm's answer does not have the shape of its tool",
            }
        })
    }

    pub(super) async fn call_unit<A: Serialize + Sync>(
        &self,
        tool: &'static str,
        args: &A,
    ) -> Result<(), FarmError> {
        self.transport.call(tool, arguments(args)?).await.map(drop)
    }
}

pub async fn result_document(
    http: &reqwest::Client,
    link: &FarmResultLink,
) -> Result<FarmResultDocument, FarmError> {
    let url = link.checked_url().ok_or(FarmError::Protocol {
        what: "the result link is not one this client follows",
    })?;
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|error| FarmError::Fetch(error.without_url()))?;
    if !response.status().is_success() {
        return Err(FarmError::Refused {
            code: format!("http_{}", response.status().as_u16()),
            kind: FarmRefusalKind::Failed,
            field: None,
        });
    }
    response
        .json()
        .await
        .map_err(|error| FarmError::Fetch(error.without_url()))
}

fn arguments<A: Serialize>(args: &A) -> Result<FarmArguments, FarmError> {
    match serde_json::to_value(args) {
        Ok(serde_json::Value::Object(map)) => Ok(map),
        _ => Err(FarmError::Protocol {
            what: "a tool's arguments must encode as an object",
        }),
    }
}
