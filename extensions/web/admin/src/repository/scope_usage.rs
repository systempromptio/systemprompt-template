//! A scope's thirty-day gateway figures: its members' requests summed, where
//! `members` pairs each scope id with one member user id.

use std::collections::HashMap;

use systemprompt::identifiers::UserId;

use super::{CoreRepositories, RepoError};

pub(crate) async fn usage_30d_by_scope(
    core: &CoreRepositories,
    members: Vec<(String, String)>,
) -> Result<HashMap<String, crate::types::Usage30d>, RepoError> {
    use systemprompt::ai::repository::{AiRequestDimension, AiRequestFilter};
    let mut ids: Vec<UserId> = members.iter().map(|(_, u)| UserId::new(u)).collect();
    ids.sort_by(|a, b| a.as_str().cmp(b.as_str()));
    ids.dedup();
    let filter = AiRequestFilter {
        since: Some(chrono::Utc::now() - chrono::Duration::days(30)),
        user_ids: Some(ids),
        ..AiRequestFilter::default()
    };
    let by_user: HashMap<String, (i64, i64)> = core
        .requests
        .aggregate(&filter, Some(AiRequestDimension::User), None, 100_000)
        .await?
        .into_iter()
        .map(|g| (g.key, (g.requests, g.cost_microdollars)))
        .collect();
    let mut usage: HashMap<String, crate::types::Usage30d> = HashMap::new();
    for (scope, user) in members {
        let Some(&(requests, cost)) = by_user.get(&user) else {
            continue;
        };
        let entry = usage.entry(scope).or_insert(crate::types::Usage30d {
            active_members_30d: 0,
            requests_30d: 0,
            cost_30d_microdollars: 0,
        });
        entry.active_members_30d += 1;
        entry.requests_30d += requests;
        entry.cost_30d_microdollars += cost;
    }
    Ok(usage)
}
