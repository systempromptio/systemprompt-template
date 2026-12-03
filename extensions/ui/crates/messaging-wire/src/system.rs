//! The codes a system message carries.
//!
//! A message with `author_kind` `system` holds one of these codes as its
//! body; the client shows its own words for it. The turn budget bounds how
//! many agent turns an agent-only conversation runs before a person refills
//! it.

pub const AGENT_UNAVAILABLE: &str = "agent_unavailable";
pub const TURN_BUDGET_SPENT: &str = "turn_budget_spent";

pub const DEFAULT_TURN_BUDGET: i32 = 8;
pub const MAX_TURN_BUDGET: i32 = 20;
