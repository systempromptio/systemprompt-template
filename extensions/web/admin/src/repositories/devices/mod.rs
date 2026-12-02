//! Reads and revocations for the device fleet: bridge sessions, personal
//! access tokens, device certificates, and enrolment links still unclaimed.
//!
//! The four are one page because they are one question — "what is holding a
//! credential to this platform, and is it still alive?" — asked of four
//! core ledgers. Core returns every holder or row; the paging, the state
//! filter and the sort happen here, over typed rows, so the count on the KPI
//! tile and the badge on the row come from one predicate.

pub mod certs;
pub mod links;
pub mod pats;
pub mod sessions;
pub mod stats;

use std::cmp::Ordering;
use systemprompt::identifiers::UserId;


// Why: a bridge that has not called home in a week is not a bridge anyone is
// using; it is a credential still valid on a machine nobody is watching. Seven
// days is a working week, so a laptop closed on Friday is not reported as
// abandoned on Monday.
pub const STALE_AFTER_DAYS: i64 = 7;

fn by_key_nulls_last<K: PartialOrd>(a: Option<K>, b: Option<K>, desc: bool) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => {
            let ord = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
            if desc { ord.reverse() } else { ord }
        },
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

pub(crate) fn sort_page<T, K: PartialOrd>(
    mut rows: Vec<T>,
    key: impl Fn(&T) -> Option<K>,
    user: impl Fn(&T) -> &UserId,
    desc: bool,
    (limit, offset): (i64, i64),
) -> (Vec<T>, i64) {
    rows.sort_by(|a, b| {
        by_key_nulls_last(key(a), key(b), desc).then_with(|| user(a).as_str().cmp(user(b).as_str()))
    });
    let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let skip = usize::try_from(offset.max(0)).unwrap_or(usize::MAX);
    let take = usize::try_from(limit.max(0)).unwrap_or(usize::MAX);
    (rows.into_iter().skip(skip).take(take).collect(), total)
}

pub(crate) fn user_ids(ids: &[String]) -> Vec<UserId> {
    ids.iter().map(UserId::new).collect()
}
