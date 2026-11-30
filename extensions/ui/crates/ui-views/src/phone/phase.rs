//! The library's `FeaturePhase` read into the shared views' load states,
//! without loss: an empty read is `Empty`, a read kept after a later one
//! failed is `Stale` with how long ago it was fresh and why, and an action
//! in flight keeps the content. Each destination names its faults in its
//! own words, passed as `cause`.

use std::time::SystemTime;

use chrono::{DateTime, Utc};
use systemprompt_mobile::{FeatureFault, FeaturePhase};
use systemprompt_screens::governance::{Ago, ago};

use crate::governance::PageLoad;
use crate::transcript::Load;

/// How a destination says what a fault means, in its own words.
pub type Cause = fn(&FeatureFault) -> &'static str;

pub const OFFLINE: &str = "This phone cannot reach the instance.";

#[must_use]
pub fn since(at: SystemTime, now: SystemTime) -> Ago {
    ago(DateTime::<Utc>::from(at), DateTime::<Utc>::from(now))
}

// Why: a refresh that failed because the instance was out of reach says
// so; any other fault is the destination's words for it.
fn stale_cause(fault: &FeatureFault, cause: Cause) -> String {
    match fault {
        FeatureFault::Network { .. } => OFFLINE.to_owned(),
        other => cause(other).to_owned(),
    }
}

#[must_use]
pub fn page_load(phase: &FeaturePhase, now: SystemTime, cause: Cause) -> PageLoad {
    match phase {
        FeaturePhase::Loading => PageLoad::Loading,
        FeaturePhase::Empty => PageLoad::Empty,
        FeaturePhase::Content | FeaturePhase::Waiting => PageLoad::Ready,
        FeaturePhase::Stale { since: at, fault } => PageLoad::Stale {
            since: since(*at, now),
            cause: stale_cause(fault, cause),
        },
        FeaturePhase::Error { fault } => PageLoad::Failed {
            cause: cause(fault).to_owned(),
        },
    }
}

#[must_use]
pub fn transcript_load(phase: &FeaturePhase, now: SystemTime, cause: Cause) -> Load {
    match phase {
        FeaturePhase::Loading => Load::Loading,
        FeaturePhase::Empty => Load::Empty,
        FeaturePhase::Content | FeaturePhase::Waiting => Load::Ready,
        FeaturePhase::Stale { since: at, fault } => Load::Stale {
            since: since(*at, now),
            cause: stale_cause(fault, cause),
        },
        FeaturePhase::Error { fault } => Load::Failed {
            cause: cause(fault).to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use systemprompt_mobile::TransportFailure;

    use super::*;

    const fn words(_: &FeatureFault) -> &'static str {
        "refused"
    }

    #[test]
    fn every_phase_has_its_own_state() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        assert_eq!(
            page_load(&FeaturePhase::Loading, now, words),
            PageLoad::Loading
        );
        assert_eq!(page_load(&FeaturePhase::Empty, now, words), PageLoad::Empty);
        assert_eq!(
            page_load(&FeaturePhase::Waiting, now, words),
            PageLoad::Ready
        );
        assert_eq!(
            transcript_load(&FeaturePhase::Empty, now, words),
            Load::Empty
        );
    }

    #[test]
    fn a_stale_read_keeps_when_and_why() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        let at = now - Duration::from_secs(300);
        let refused = FeaturePhase::Stale {
            since: at,
            fault: FeatureFault::PolicyDenied,
        };
        assert_eq!(
            page_load(&refused, now, words),
            PageLoad::Stale {
                since: Ago::Minutes(5),
                cause: "refused".to_owned(),
            }
        );
        let unreachable = FeaturePhase::Stale {
            since: at,
            fault: FeatureFault::Network {
                failure: TransportFailure::Connect,
            },
        };
        assert_eq!(
            transcript_load(&unreachable, now, words),
            Load::Stale {
                since: Ago::Minutes(5),
                cause: OFFLINE.to_owned(),
            }
        );
    }
}
