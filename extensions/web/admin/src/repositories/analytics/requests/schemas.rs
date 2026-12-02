//! The tool schemas one request carried, as stored by the gateway.
//!
//! `offered_tools` is the client's `tools` array and `prepared_tools` is the
//! array that went upstream in the provider's wire shape; the two digests and
//! the request-body accounting say how much of the raw body survived the
//! audit payload cap. The page pairs the arrays itself
//! (`types::tool_schema_diff`).

pub use systemprompt::ai::repository::PreparedPayload as RequestSchemaRow;
use systemprompt::identifiers::AiRequestId;

use crate::repositories::{AnalyticsRepository, RepoError};

impl AnalyticsRepository {
    pub async fn find_request_schemas(
        &self,
        ai_request_id: &str,
    ) -> Result<Option<RequestSchemaRow>, RepoError> {
        Ok(self
            .core
            .payloads
            .find_prepared(&AiRequestId::new(ai_request_id))
            .await?)
    }
}
