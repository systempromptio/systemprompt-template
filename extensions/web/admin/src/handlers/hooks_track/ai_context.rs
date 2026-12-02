//! Formats a session's recorded activity into the context block sent to the
//! model.

use systemprompt::identifiers::{SessionId, UserId};


use crate::repositories::dashboard::hooks_track;

use crate::types::ENTITY_SKILL;

use super::session_summary;
use crate::repositories::AdminRepositories;

fn format_user_messages(messages: &[String]) -> Option<String> {
    if messages.is_empty() {
        return None;
    }
    let numbered: Vec<String> = messages
        .iter()
        .enumerate()
        .map(|(i, msg)| format!("{}. \"{}\"", i + 1, msg))
        .collect();
    Some(format!(
        "USER MESSAGES (chronological):\n{}",
        numbered.join("\n")
    ))
}

fn format_skills(skills: &[&str]) -> Option<String> {
    if skills.is_empty() {
        return None;
    }
    Some(format!("SKILLS USED: {}", skills.join(", ")))
}

fn format_session_metrics(m: &hooks_track::SessionMetricsRow) -> Vec<String> {
    let mut parts = Vec::new();
    let files_count = m.unique_files_touched.unwrap_or(0);
    let user_p = m.user_prompts.unwrap_or(0);
    let auto_a = m.automated_actions.unwrap_or(0);

    let mut metadata_parts = Vec::new();
    if !m.client_source.is_empty() {
        metadata_parts.push(format!("Client={}", m.client_source));
    }
    if !m.permission_mode.is_empty() {
        metadata_parts.push(format!("Mode={}", m.permission_mode));
    }
    if !m.model.is_empty() {
        metadata_parts.push(format!("Model={}", m.model));
    }
    if !metadata_parts.is_empty() {
        parts.push(format!("SESSION METADATA: {}", metadata_parts.join(", ")));
    }

    let mut session_parts = Vec::new();
    if user_p > 0 || auto_a > 0 {
        session_parts.push(format!(
            "{user_p} user prompts, {auto_a} automated tool calls"
        ));
    } else {
        session_parts.push(format!("{} prompts", m.prompts));
    }
    session_parts.push(format!("{files_count} files touched"));
    if m.errors > 0 {
        session_parts.push(format!("{} errors", m.errors));
    }
    if m.subagent_spawns > 0 {
        session_parts.push(format!("{} subagents", m.subagent_spawns));
    }
    parts.push(format!("SESSION: {}", session_parts.join(", ")));

    parts
}

fn format_session_timing(t: &hooks_track::SessionTimingRow) -> Option<String> {
    if let (Some(started), Some(ended)) = (t.started, t.ended) {
        let duration_secs = (ended - started).num_seconds().max(0);
        let duration_mins = duration_secs / 60;
        let start_time = started.format("%H:%M");
        let end_time = ended.format("%H:%M");
        Some(format!(
            "SESSION TIMING: Started {start_time}, Ended {end_time} ({duration_mins} minutes)"
        ))
    } else {
        None
    }
}

pub(crate) async fn gather_analysis_context(
    repos: &AdminRepositories,
    user_id: &UserId,
    session_id: &SessionId,
) -> String {
    let mut parts = Vec::new();

    let user_messages = repos
        .dashboard
        .list_user_messages(session_id, user_id)
        .await;

    if let Some(msg_part) = format_user_messages(&user_messages) {
        parts.push(msg_part);
    }

    let entity_links = repos
        .dashboard
        .list_session_entity_links(session_id)
        .await
        .unwrap_or_else(|e| {
            tracing::warn!(error = %e, "Failed to fetch session entity links");
            Vec::new()
        });

    let skills: Vec<&str> = entity_links
        .iter()
        .filter(|e| e.entity_type == ENTITY_SKILL)
        .map(|e| e.entity_name.as_str())
        .collect();

    if let Some(skills_part) = format_skills(&skills) {
        parts.push(skills_part);
    }

    let metrics = repos.dashboard.find_session_metrics(session_id).await;

    if let Some(m) = metrics {
        parts.extend(format_session_metrics(&m));
    }

    let timing = repos
        .dashboard
        .find_session_timing(session_id, user_id)
        .await;

    if let Some(t) = timing
        && let Some(timing_part) = format_session_timing(&t)
    {
        parts.push(timing_part);
    }

    parts.join("\n\n")
}

pub fn build_full_context(
    analysis_context: &str,
    events_ctx: Option<&session_summary::GeneratedSessionSummary>,
) -> String {
    events_ctx.map_or_else(
        || analysis_context.to_owned(),
        |s| {
            let tags_part = if s.tags.is_empty() {
                String::new()
            } else {
                format!("\nTags: {}", s.tags)
            };
            if analysis_context.is_empty() {
                format!("{}{tags_part}", s.summary)
            } else {
                format!("{analysis_context}\nActivity: {}{tags_part}", s.summary)
            }
        },
    )
}

pub(crate) async fn resolve_last_message(
    repos: &AdminRepositories,
    user_id: &UserId,
    session_id: &SessionId,
    direct_message: Option<&str>,
) -> String {
    if let Some(msg) = direct_message.filter(|m| !m.is_empty()) {
        return msg.to_owned();
    }

    repos.dashboard.get_last_message(session_id, user_id).await
}
