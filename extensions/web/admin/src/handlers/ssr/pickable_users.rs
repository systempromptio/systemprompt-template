//! The account list behind every server-rendered person picker.
//!
//! A `<select>` of every account works without JavaScript and is enough at
//! this instance's size; the list is capped so a large directory renders a
//! page rather than a stall, and the cap is reported by the caller.


use super::types::PickableUserView;
use crate::error::AdminResult;
use crate::repositories;
use crate::repositories::AdminRepositories;

pub(crate) const PICKABLE_USER_LIMIT: usize = 200;

pub(crate) async fn list_pickable_users(
    repos: &AdminRepositories,
    selected: Option<&str>,
) -> AdminResult<Vec<PickableUserView>> {
    Ok(repos
        .users
        .list_users(&repositories::scope::SubjectScope::All)
        .await?
        .into_iter()
        .take(PICKABLE_USER_LIMIT)
        .map(|u| {
            let id = u.user_id.as_str().to_owned();
            PickableUserView {
                label: u
                    .email
                    .as_ref()
                    .map(ToString::to_string)
                    .or(u.display_name)
                    .unwrap_or_else(|| id.clone()),
                selected: selected == Some(id.as_str()),
                id,
            }
        })
        .collect())
}
