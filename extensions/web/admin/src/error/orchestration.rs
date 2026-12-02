//! Git-source sync failures retain their HTTP classification.

use super::AdminError;
use systemprompt::traits::GitSourceSyncError;

impl From<GitSourceSyncError> for AdminError {
    fn from(error: GitSourceSyncError) -> Self {
        match error {
            GitSourceSyncError::CredentialUnavailable => {
                Self::Conflict("The source's stored credential is not available".to_owned())
            },
            GitSourceSyncError::NotGitSource => {
                Self::Conflict("The source is not a registered Git source of this owner".to_owned())
            },
            error @ (GitSourceSyncError::Audit(_) | GitSourceSyncError::Failed(_)) => {
                Self::internal(error)
            },
        }
    }
}
