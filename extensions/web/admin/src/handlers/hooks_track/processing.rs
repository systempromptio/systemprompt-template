//! Post-insert processing dispatched once a hook event is persisted.

use std::sync::Arc;

use systemprompt::ai::AiService;
use systemprompt::identifiers::{SessionId, UserId};

use crate::event_hub::EventHub;
use crate::numeric;
use crate::repositories::dashboard::{conversation_analytics, usage_aggregations};

use crate::types::webhook::{HookEvent, HookEventPayload};
use crate::types::{ENTITY_SKILL, EVENT_SESSION_END, EVENT_SESSION_START, EVENT_STOP};

use super::{ai_summary, entity, helpers};
use crate::repositories::AdminRepositories;

#[derive(Debug, Clone, Copy)]
pub(super) struct ProcessInsertedEventParams<'a> {
    pub repos: &'a AdminRepositories,
    pub user_id: &'a UserId,
    pub session_id: &'a SessionId,
    pub event_type: &'a str,
    pub tool_name: Option<&'a str>,
    pub content_input_bytes: i64,
    pub content_output_bytes: i64,
    pub loc_added: i64,
    pub loc_removed: i64,
    pub payload: &'a HookEventPayload,
    pub event_hub: &'a EventHub,
    pub ai_service: Option<&'a Arc<AiService>>,
    pub jwt_token: &'a str,
}

pub(super) async fn process_inserted_event(params: &ProcessInsertedEventParams<'_>) {
    let repos = params.repos;
    let user_id = params.user_id;
    let session_id = params.session_id;
    let event_type = params.event_type;
    let payload = params.payload;
    let today = chrono::Utc::now().date_naive();

    repos
        .dashboard
        .upsert_daily_aggregation(&usage_aggregations::DailyAggregationParams {
            user_id,
            date: &today,
            event_type,
            tool_name: params.tool_name,
            content_input_bytes: params.content_input_bytes,
            content_output_bytes: params.content_output_bytes,
            loc_added: params.loc_added,
            loc_removed: params.loc_removed,
            is_error: matches!(&payload.event, HookEvent::PostToolUseFailure(_)),
        })
        .await;

    super::commits::record_observed_commits(repos, user_id, session_id, payload).await;

    let has_session = !session_id.as_str().is_empty();

    if has_session {
        update_session_tracking(params).await;
        track_session_entity(repos, user_id, session_id, payload).await;
    }

    handle_prompt_title(repos, event_type, session_id, payload).await;

    if event_type == EVENT_STOP && has_session {
        handle_session_analysis(params).await;
        handle_apm_and_concurrent(params).await;
    }

    if event_type == EVENT_SESSION_END && has_session {
        handle_session_end(params).await;
    }

    params.event_hub.notify(user_id).await;
}

async fn update_session_tracking(params: &ProcessInsertedEventParams<'_>) {
    let file_path = helpers::extract_file_path(params.payload);
    params
        .repos
        .dashboard
        .refresh_session_summary(params.session_id, file_path.as_deref())
        .await;

    if params.event_type == EVENT_SESSION_START
        && let HookEvent::SessionStart(ref data) = params.payload.event
    {
        params
            .repos
            .dashboard
            .update_session_metadata(
                params.session_id,
                &data.source,
                &data.model,
                &params.payload.common.permission_mode,
            )
            .await;
    }

    if !params.payload.common.permission_mode.is_empty() && params.event_type != EVENT_SESSION_START
    {
        params
            .repos
            .dashboard
            .update_session_permission_mode(
                params.session_id,
                &params.payload.common.permission_mode,
            )
            .await;
    }
}

async fn track_session_entity(
    repos: &AdminRepositories,
    user_id: &UserId,
    session_id: &SessionId,
    payload: &HookEventPayload,
) {
    let Some((entity_type, entity_name)) = entity::detect_entity(payload) else {
        return;
    };
    let entity_id = if entity_type == ENTITY_SKILL {
        Some(
            entity_name
                .rsplit_once(':')
                .map_or(entity_name.as_str(), |(_, slug)| slug)
                .to_owned(),
        )
    } else {
        None
    };
    if let Err(e) = repos
        .dashboard
        .upsert_session_entity_link(
            user_id,
            conversation_analytics::EntityLinkInput {
                session_id: session_id.as_str(),
                entity_type,
                entity_name: &entity_name,
                entity_id: entity_id.as_deref(),
            },
        )
        .await
    {
        tracing::warn!(error = %e, "Failed to upsert session entity link");
    }
}

async fn handle_prompt_title(
    repos: &AdminRepositories,
    event_type: &str,
    session_id: &SessionId,
    payload: &HookEventPayload,
) {
    if event_type != "UserPromptSubmit" || session_id.as_str().is_empty() {
        return;
    }
    if let HookEvent::UserPromptSubmit(ref data) = payload.event
        && !data.prompt.is_empty()
    {
        let initial_title = helpers::derive_title(&data.prompt);
        repos
            .dashboard
            .update_session_title_if_empty(session_id, &initial_title)
            .await;
    }
}

async fn handle_session_analysis(params: &ProcessInsertedEventParams<'_>) {
    run_ai_analysis(params).await;
}

async fn handle_session_end(params: &ProcessInsertedEventParams<'_>) {
    if let Err(e) = params
        .repos
        .dashboard
        .mark_session_ended(params.session_id)
        .await
    {
        tracing::warn!(error = %e, session_id = %params.session_id.as_str(), "mark_session_ended failed");
    }
}

async fn run_ai_analysis(params: &ProcessInsertedEventParams<'_>) {
    if let Some(ai) = params.ai_service {
        let direct_msg = if let HookEvent::Stop(ref d) = params.payload.event {
            d.last_assistant_message
                .as_deref()
                .filter(|m| !m.is_empty())
        } else {
            None
        };
        ai_summary::run_analysis_for_session(ai_summary::RunAnalysisParams {
            repos: params.repos,
            ai_service: ai,
            user_id: params.user_id,
            session_id: params.session_id,
            jwt_token: params.jwt_token,
            direct_message: direct_msg,
        })
        .await;
    }
}

async fn handle_apm_and_concurrent(params: &ProcessInsertedEventParams<'_>) {
    let repos = params.repos;
    let user_id = params.user_id;
    let session_id = params.session_id;

    let (apm, eapm) = repos.dashboard.calculate_session_apm(session_id).await;

    let concurrent_raw = match repos
        .dashboard
        .count_concurrent_sessions(user_id, session_id)
        .await
    {
        Ok(v) => v,
        Err(e) => {
            tracing::error!(
                error = %e,
                session_id = %session_id.as_str(),
                "Failed to count concurrent sessions for APM"
            );
            return;
        },
    };

    let concurrent = numeric::saturating_i32(concurrent_raw) + 1;

    repos
        .dashboard
        .update_session_apm(session_id, apm, eapm, concurrent)
        .await;
}
