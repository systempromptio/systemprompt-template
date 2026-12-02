//! Enrolment links issued and not yet claimed.
//!
//! A link is a ten-minute promise: a code was handed to somebody so their
//! machine could enrol itself. Only the hash is stored, so nothing here can
//! reveal the code — the listing exists to answer "who is mid-enrolment right
//! now", which is the question an operator asks when a colleague says the
//! bridge will not connect.
//!
//! Expired codes are listed alongside live ones rather than filtered away. A
//! code that ran out is the commonest reason an enrolment failed, and a page
//! that hid it would answer "nothing pending" to somebody staring at a
//! bridge that never linked. They are read per person, because a code has no
//! identity of its own: five rows for one name say nothing five times.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use systemprompt::identifiers::UserId;

use super::{sort_page, user_ids};
use crate::repositories::{DevicesRepository, RepoError};

#[derive(Debug, Clone)]
pub struct PendingLinkRow {
    pub user_id: UserId,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub is_expired: bool,
}

#[derive(Debug, Clone)]
pub struct LinkUserRow {
    pub user_id: UserId,
    pub user_name: String,
    pub total: i64,
    pub pending: i64,
    pub newest_created_at: DateTime<Utc>,
    pub latest_expires_at: DateTime<Utc>,
}

impl DevicesRepository {
    pub async fn list_pending_link_users_paged(
        &self,
        sort: &str,
        dir: &str,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<LinkUserRow>, i64), RepoError> {
        let now = Utc::now();
        let mut by_user: HashMap<UserId, (i64, i64, DateTime<Utc>, DateTime<Utc>)> = HashMap::new();
        for code in self.core.oauth.list_pending_exchange_codes(None).await? {
            let entry =
                by_user
                    .entry(code.user_id)
                    .or_insert((0, 0, code.created_at, code.expires_at));
            entry.0 += 1;
            entry.1 += i64::from(code.expires_at >= now);
            entry.2 = entry.2.max(code.created_at);
            entry.3 = entry.3.max(code.expires_at);
        }
        let ids: Vec<UserId> = by_user.keys().cloned().collect();
        let names = self.core.user_names(&ids).await?;
        let rows: Vec<LinkUserRow> = by_user
            .into_iter()
            .filter_map(|(user_id, (total, pending, newest, latest))| {
                Some(LinkUserRow {
                    user_name: names.get(&user_id)?.clone(),
                    user_id,
                    total,
                    pending,
                    newest_created_at: newest,
                    latest_expires_at: latest,
                })
            })
            .collect();
        let key = |r: &LinkUserRow| {
            Some(if sort == "expires" {
                r.latest_expires_at
            } else {
                r.newest_created_at
            })
        };
        Ok(sort_page(
            rows,
            key,
            |r| &r.user_id,
            dir != "asc",
            (limit, offset),
        ))
    }

    pub async fn list_pending_links_for_users(
        &self,
        user_ids_in: &[String],
    ) -> Result<Vec<PendingLinkRow>, RepoError> {
        let now = Utc::now();
        Ok(self
            .core
            .oauth
            .list_pending_exchange_codes(Some(&user_ids(user_ids_in)))
            .await?
            .into_iter()
            .map(|c| PendingLinkRow {
                is_expired: c.expires_at < now,
                user_id: c.user_id,
                created_at: c.created_at,
                expires_at: c.expires_at,
            })
            .collect())
    }
}
