//! Share-token versioning stored on `user_profile_ext`.
//!
//! Rotating `share_token_version` revokes every previously-issued share token
//! for that user; the public manifest endpoint rechecks the stored version
//! against the value encoded in the token.

use crate::repositories::UsersRepository;
use systemprompt::identifiers::UserId;

impl UsersRepository {
    // Why: A user with no `user_profile_ext` row resolves to `Ok(None)` — absence
    // of a profile is not an error here.
    pub async fn find_share_token_version(
        &self,
        user_id: &UserId,
    ) -> Result<Option<i32>, sqlx::Error> {
        let row = sqlx::query!(
            "SELECT share_token_version FROM user_profile_ext WHERE user_id = $1",
            user_id.as_str(),
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| r.share_token_version))
    }
}
