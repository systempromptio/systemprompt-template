//! Stable event identity shared by first delivery and retries.

use crate::error::{AdminError, AdminResult};
use crate::types::webhook::HookEventPayload;
use sha2::{Digest, Sha256};
use systemprompt::identifiers::{SessionId, UserId};

pub(super) fn compute_dedup_key(
    user_id: &UserId,
    session_id: &SessionId,
    payload: &HookEventPayload,
) -> AdminResult<String> {
    let identity = (
        user_id.as_str(),
        session_id.as_str(),
        payload.event_name(),
        payload
            .delivery_id()
            .map_err(|e| AdminError::invalid("hook event", e))?,
    );
    let encoded = serde_json::to_vec(&identity)?;
    Ok(hex::encode(Sha256::digest(encoded)))
}
