//! Allow/deny/secret rollups: overall and per-policy, lifetime and windowed.
#![cfg(feature = "governance-ssr")]


use super::{GovernanceCounts, PerPolicyCounts};
use crate::repositories::GovernanceRepository;
