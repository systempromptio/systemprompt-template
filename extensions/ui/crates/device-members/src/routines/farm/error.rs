//! Every way a farm call fails, as the four outcomes a person meets.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use std::time::Duration;

use systemprompt::device::client::ClientError;

use super::wire::FarmFault;

const QUOTA: &str = "quota_exceeded";
const BUDGET: &str = "exceeds_tenant_budget";
const REVOKED: [&str; 6] = [
    "farm_access_revoked",
    "no_access",
    "token_invalid",
    "token_expired",
    "insufficient_scope",
    "service_not_running",
];
const CONFLICTS: [&str; 8] = [
    "task_not_cancellable",
    "task_not_terminal",
    "schedule_finished",
    "schedule_not_active",
    "schedule_overlap",
    "agent_in_use_by_schedule",
    "agent_slug_taken",
    "no_open_question",
];
const INVALID_SUFFIXES: [&str; 5] = [
    "_invalid",
    "_required",
    "_unknown",
    "_too_large",
    "_too_short",
];

/// Why a farm call did not succeed.
///
/// `code` is always the farm's own lower-case slug (or the transport's, such as
/// `too_large` or `http_404`), so a view names the sentence from it.
#[derive(Debug, thiserror::Error)]
pub enum FarmError {
    #[error("the farm refused the request ({code})")]
    Refused {
        code: String,
        kind: FarmRefusalKind,
        field: Option<String>,
    },
    #[error("the farm is at capacity for this account ({code})")]
    Unpaid {
        code: String,
        limit: Option<String>,
        max: Option<u64>,
    },
    #[error("this account has no access to the farm ({code})")]
    Revoked { code: String },
    #[error("the farm could not be reached")]
    Unreachable { cause: UnreachableCause },
    #[error("a farm request cannot carry a credential-shaped key")]
    SecretArgument,
    #[error("the farm answered in a shape this client does not read: {what}")]
    Protocol { what: &'static str },
    #[error("the result document could not be read")]
    Fetch(#[source] reqwest::Error),
    #[error("the instance refused the farm call")]
    Instance(#[source] ClientError),
}

/// What kind of refusal the farm answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmRefusalKind {
    NotFound,
    Conflict,
    Invalid,
    Failed,
}

/// Why the farm could not be reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnreachableCause {
    Timeout,
    Network,
    RateLimited { retry_after: Option<Duration> },
    Gateway { status: u16 },
    Retryable { code: String },
}

impl FarmError {
    pub fn from_fault(fault: &FarmFault) -> Self {
        let code = fault.code.clone();
        let details = fault.details.as_ref();
        if code == QUOTA || code == BUDGET {
            return Self::Unpaid {
                code,
                limit: details.and_then(|d| d.limit.clone()),
                max: details.and_then(|d| d.max),
            };
        }
        if REVOKED.contains(&code.as_str()) {
            return Self::Revoked { code };
        }
        if fault.retryable == Some(true) {
            return Self::Unreachable {
                cause: UnreachableCause::Retryable { code },
            };
        }
        let field = details.and_then(|d| d.field.clone());
        let kind = refusal_kind(&code, field.is_some());
        Self::Refused { code, kind, field }
    }

    pub fn code(&self) -> &str {
        match self {
            Self::Refused { code, .. } | Self::Unpaid { code, .. } | Self::Revoked { code } => code,
            Self::Unreachable { cause } => match cause {
                UnreachableCause::Timeout => "timeout",
                UnreachableCause::Network => "network",
                UnreachableCause::RateLimited { .. } => "rate_limited",
                UnreachableCause::Gateway { .. } => "gateway",
                UnreachableCause::Retryable { code } => code,
            },
            Self::SecretArgument => "secret_argument",
            Self::Protocol { .. } => "protocol",
            Self::Fetch(_) => "fetch",
            Self::Instance(_) => "instance",
        }
    }

    pub const fn is_unreachable(&self) -> bool {
        matches!(self, Self::Unreachable { .. })
    }
}

impl From<ClientError> for FarmError {
    fn from(error: ClientError) -> Self {
        match &error {
            ClientError::Unreachable { cause, .. } => Self::Unreachable {
                cause: if cause.is_timeout() {
                    UnreachableCause::Timeout
                } else {
                    UnreachableCause::Network
                },
            },
            ClientError::RateLimited { retry_after, .. } => Self::Unreachable {
                cause: UnreachableCause::RateLimited {
                    retry_after: *retry_after,
                },
            },
            ClientError::Unauthorized { .. } | ClientError::SessionMismatch { .. } => {
                Self::Revoked {
                    code: "unauthorized".to_owned(),
                }
            },
            _ => Self::Instance(error),
        }
    }
}

fn refusal_kind(code: &str, has_field: bool) -> FarmRefusalKind {
    if code == "not_found" || code.ends_with("_not_found") {
        FarmRefusalKind::NotFound
    } else if CONFLICTS.contains(&code) || code.ends_with("_conflict") {
        FarmRefusalKind::Conflict
    } else if has_field
        || code == "limits_exceed_tenant_policy"
        || INVALID_SUFFIXES.iter().any(|suffix| code.ends_with(suffix))
    {
        FarmRefusalKind::Invalid
    } else {
        FarmRefusalKind::Failed
    }
}
