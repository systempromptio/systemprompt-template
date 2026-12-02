//! `GET /admin/api/conversations/:session_id/raw` — capability-gated raw
//! bodies.
//!
//! Returns the un-redacted text of every turn for a session, keyed by ordinal.
//! Refused with 403 unless the caller is admin or holds the `auditor` role.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, State};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use systemprompt::identifiers::SessionId;

use crate::error::{AdminError, AdminResult};
use crate::repositories::AdminRepositories;
use crate::repositories::analytics::RawTurnBody;
use crate::types::UserContext;

#[derive(Debug, Serialize)]
pub(super) struct RawTranscriptEnvelope {
    pub session_id: SessionId,
    pub turns: Vec<RawTurnBody>,
}

pub(crate) async fn conversations_raw(
    Extension(user_ctx): Extension<UserContext>,
    State(repos): State<Arc<AdminRepositories>>,
    Path(session_id): Path<String>,
) -> AdminResult<Response> {
    let session_id = SessionId::new(session_id);
    // Why: raw evidence is read by id with no owner scope; the
    // write_boundaries contract covers the console reader's refusal.
    if !crate::types::roles_grant_evidence(&user_ctx.roles) {
        return Err(AdminError::Forbidden(
            "Admin or auditor role required".to_owned(),
        ));
    }

    let turns = repos
        .analytics
        .find_raw_turns(&session_id)
        .await?
        .ok_or_else(|| AdminError::NotFound(format!("No transcript for session {session_id}")))?;
    Ok(Json(RawTranscriptEnvelope { session_id, turns }).into_response())
}
