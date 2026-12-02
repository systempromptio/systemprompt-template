//! Timeline and summary reads over recorded activity.

use systemprompt::identifiers::UserId;

use crate::activity::{
    ActivityAction, ActivityCategory, ActivityCategorySummary, ActivityTimelineEvent,
};
use crate::repositories::scope::SubjectScope;
use crate::repositories::{RepoError, UsersRepository};

impl UsersRepository {
    pub async fn list_timeline(
        &self,
        scope: &SubjectScope,
    ) -> Result<Vec<ActivityTimelineEvent>, RepoError> {
        let users = self.list_scoped_people(scope).await?;
        let ids: Vec<String> = users.iter().map(|u| u.id.to_string()).collect();
        let mut events = sqlx::query_as!(
            ActivityTimelineEvent,
            r#"SELECT id, user_id AS "user_id!: UserId", '' AS "display_name!",
                  category AS "category: ActivityCategory",
                  action AS "action: ActivityAction",
                  entity_type, entity_name, description, created_at
             FROM user_activity
            WHERE user_id = ANY($1)
            ORDER BY created_at DESC LIMIT 50"#,
            &ids
        )
        .fetch_all(&self.pool)
        .await?;
        let names: std::collections::HashMap<String, String> = users
            .iter()
            .map(|u| (u.id.to_string(), crate::repositories::display_name(u)))
            .collect();
        for event in &mut events {
            event.display_name = names
                .get(event.user_id.as_str())
                .cloned()
                .unwrap_or_default();
        }
        Ok(events)
    }

    // Why: the gateway member's requests are part of a person's feed in the builds
    // that link it; they are read beside the console feed and merged by time.
    pub async fn list_user_recent_activity(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ActivityTimelineEvent>, RepoError> {
        let feed = self.list_console_activity(user_id).await?;
        #[cfg(feature = "gateway")]
        let feed = {
            let mut feed = feed;
            feed.extend(self.list_gateway_activity(user_id).await?);
            feed.sort_by_key(|e| std::cmp::Reverse(e.created_at));
            feed.truncate(FEED_LIMIT);
            feed
        };
        Ok(feed)
    }

    async fn user_display_name(&self, user_id: &UserId) -> Result<String, RepoError> {
        Ok(self.core.users.find_by_id(user_id).await?.map_or_else(
            || user_id.to_string(),
            |u| crate::repositories::display_name(&u),
        ))
    }

    async fn list_console_activity(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ActivityTimelineEvent>, RepoError> {
        let name = self.user_display_name(user_id).await?;
        Ok(sqlx::query_as!(
            ActivityTimelineEvent,
            r#"SELECT id AS "id!", user_id AS "user_id!: UserId",
                  $2::TEXT AS "display_name!",
                  category AS "category!: ActivityCategory",
                  action AS "action!: ActivityAction",
                  entity_type, entity_name, description AS "description!", created_at AS "created_at!"
             FROM user_activity
            WHERE user_id = $1
            ORDER BY created_at DESC LIMIT 50"#,
            user_id.as_str(),
            name
        )
        .fetch_all(&self.pool)
        .await?)
    }

    #[cfg(feature = "gateway")]
    async fn list_gateway_activity(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ActivityTimelineEvent>, RepoError> {
        use systemprompt::ai::repository::AiRequestFilter;
        use systemprompt::traits::RequestStatus;
        let name = self.user_display_name(user_id).await?;
        let filter = AiRequestFilter {
            user_ids: Some(vec![user_id.clone()]),
            ..AiRequestFilter::default()
        };
        Ok(self
            .core
            .requests
            .list(&filter, 50, 0)
            .await?
            .into_iter()
            .map(|r| ActivityTimelineEvent {
                id: r.id.to_string(),
                user_id: r.user_id,
                display_name: name.clone(),
                category: ActivityCategory::Prompt,
                action: ActivityAction::Submitted,
                entity_type: Some("gateway_route".to_owned()),
                description: {
                    let model = r.model.as_deref().unwrap_or_default();
                    let provider = r.provider.as_deref().unwrap_or_default();
                    if r.status == RequestStatus::Completed {
                        format!("Gateway request to {model} ({provider})")
                    } else {
                        format!("Gateway request to {model} ({provider}): {}", r.status)
                    }
                },
                entity_name: r.model,
                created_at: r.created_at,
            })
            .collect())
    }

    pub async fn list_user_activity_summary(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ActivityCategorySummary>, RepoError> {
        let counts = self.list_console_activity_counts(user_id).await?;
        #[cfg(feature = "gateway")]
        let counts = {
            let mut counts = counts;
            let filter = systemprompt::ai::repository::AiRequestFilter {
                user_ids: Some(vec![user_id.clone()]),
                ..Default::default()
            };
            let requests = self.core.requests.totals(&filter).await?.requests;
            if requests > 0 {
                counts.push(ActivityCategorySummary {
                    category: "Gateway Requests".to_owned(),
                    count: requests,
                });
                counts.sort_by_key(|c| std::cmp::Reverse(c.count));
            }
            counts
        };
        Ok(counts)
    }

    async fn list_console_activity_counts(
        &self,
        user_id: &UserId,
    ) -> Result<Vec<ActivityCategorySummary>, RepoError> {
        Ok(sqlx::query_as!(
            ActivityCategorySummary,
            r#"SELECT label AS "category!", COUNT(*)::BIGINT AS "count!"
        FROM (
            SELECT CASE category
                WHEN 'login' THEN 'Logins'
                WHEN 'skill_usage' THEN 'Skill Uses'
                WHEN 'marketplace_edit' THEN 'Edits'
                WHEN 'marketplace_connect' THEN 'Uploads'
                WHEN 'session' THEN 'Sessions'
                ELSE REPLACE(category, '_', ' ')
            END AS label
            FROM user_activity
            WHERE user_id = $1
        ) counted
        GROUP BY label
        ORDER BY COUNT(*) DESC"#,
            user_id.as_str()
        )
        .fetch_all(&self.pool)
        .await?)
    }
}


#[cfg(feature = "gateway")]
const FEED_LIMIT: usize = 50;
