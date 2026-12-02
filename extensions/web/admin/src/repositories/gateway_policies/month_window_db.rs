//! The daily rewrite behind calendar-month quota windows.
//!
//! For every enabled policy whose spec carries a monthly window (see
//! [`super::month_window`] for why one is recognisable), three writes in
//! order:
//!
//! 1. purge any bucket already sitting on today's key that was last touched
//!    before today — a key from an earlier period that happens to coincide;
//! 2. carry yesterday's bucket into today's, adding counters, so the bucket the
//!    gateway reserves against holds month-to-date usage — skipped on the first
//!    of the month, which starts from zero;
//! 3. rewrite the policy row's `window_seconds` to today's value.
//!
//! Core caches the policy for up to sixty seconds, so requests in the first
//! minute after the rewrite may still land in yesterday's bucket and are
//! not carried. That minute is the documented cost of the interim.
//!
//! A run is idempotent per day: a window already on today's value is left
//! alone, and a subject is carried once however many rows declare it.

use std::collections::HashSet;

use chrono::{DateTime, Datelike, Duration, NaiveTime, Utc};
use serde::Serialize;

use super::month_window::{
    MONTH_WINDOW_SECONDS, align_window, is_month_window, month_window_seconds,
};
use systemprompt::ai::repository::QuotaWindowKey;

use super::rows::PolicyWrite;
use crate::error::AdminResult;
use crate::repositories::GatewayPoliciesRepository;

#[derive(Debug, Default, Clone, Copy, Serialize)]
pub struct MonthWindowReport {
    pub policies_rewritten: usize,
    pub windows_rewritten: usize,
    pub buckets_carried: u64,
    pub buckets_purged: u64,
}

impl GatewayPoliciesRepository {
    pub async fn refresh_month_windows(
        &self,
        now: DateTime<Utc>,
    ) -> AdminResult<MonthWindowReport> {
        let today = now.date_naive();
        let target = month_window_seconds(today);
        // Why: discard-ok: midnight and noon exist on every date
        let today_start = today.and_time(NaiveTime::default()).and_utc();
        let yesterday_noon = (today - Duration::days(1))
            .and_time(NaiveTime::from_hms_opt(12, 0, 0).unwrap_or_default())
            .and_utc();
        let same_month = yesterday_noon.month() == now.month();

        let mut report = MonthWindowReport::default();
        let mut carried: HashSet<String> = HashSet::new();
        for row in self.list_policies().await? {
            let mut spec = row.spec.clone();
            let mut changed = 0;
            for window in &mut spec.quota_windows {
                if !is_month_window(window.window_seconds) || window.window_seconds == target {
                    continue;
                }
                let to = QuotaWindowKey {
                    subject_kind: &window.subject,
                    window_seconds: target,
                    window_start: align_window(now, target),
                };
                if row.enabled && carried.insert(window.subject.clone()) {
                    let buckets = &self.core.quota_buckets;
                    report.buckets_purged += buckets.purge_stale(to, today_start).await?;
                    // Why: the sentinel is a declaration that was never live, so
                    // there is no bucket behind it to carry; a live value from
                    // last month is a period that has ended.
                    if same_month && window.window_seconds != MONTH_WINDOW_SECONDS {
                        let from = QuotaWindowKey {
                            subject_kind: &window.subject,
                            window_seconds: window.window_seconds,
                            window_start: align_window(yesterday_noon, window.window_seconds),
                        };
                        report.buckets_carried += buckets.carry_forward(from, to).await?;
                    }
                }
                window.window_seconds = target;
                changed += 1;
            }
            if changed > 0 {
                self.upsert_policy(&PolicyWrite {
                    name: &row.name,
                    spec: &spec,
                    enabled: row.enabled,
                    priority: row.priority,
                    source: crate::authz::CONSOLE_SOURCE,
                })
                .await?;
                report.policies_rewritten += 1;
                report.windows_rewritten += changed;
            }
        }
        Ok(report)
    }
}
