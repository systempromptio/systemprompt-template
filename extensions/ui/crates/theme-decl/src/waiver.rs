//! A contrast waiver: a pair the theme knowingly ships below its threshold.
//!
//! A waiver names the scheme, the foreground and background roles, the
//! measured ratio it accepts as a floor, why, and when it was granted. It
//! holds only while the pair still fails and still measures at least the
//! floor: once the pair passes the waiver is stale, and once the ratio falls
//! under the floor it is broken. Either is reported as a violation, so the
//! list only shrinks.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::SchemeName;
use crate::names::IsoDate;
use crate::roles::Role;

/// One accepted contrast shortfall; `floor` is the lowest ratio it accepts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Waiver {
    pub scheme: SchemeName,
    pub fg: Role,
    pub bg: Role,
    pub floor: f64,
    pub reason: String,
    pub date: IsoDate,
}

impl fmt::Display for Waiver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "waiver {}: {} on {} (floor {}, {})",
            self.scheme, self.fg, self.bg, self.floor, self.date
        )
    }
}
