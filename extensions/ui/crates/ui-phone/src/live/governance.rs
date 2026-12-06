//! Governance's requests against the client's governance surface: opened and
//! watched on the first read, then read again or asked for older decisions.
//!
//! A surface that cannot be opened or a call that fails is answered to the
//! section as the problem its page says.

use std::sync::Arc;

use chrono::Utc;
use systemprompt_mobile::{Governance, MobileError};
use systemprompt_ui_sections::governance::{GovernanceAnswer, GovernanceAsked};

use super::{Inner, Update};
use crate::bind::governance::{answers, error_problem};
use crate::state::governance::GovernanceCall;

// Why: no feature of the manifest admits Governance, so its surface is
// opened by the first read, and kept for the session.
async fn opened(inner: &Arc<Inner>) -> Result<Arc<Governance>, MobileError> {
    let held = inner.surfaces().governance.clone();
    if let Some(held) = held {
        return Ok(held);
    }
    let governance = inner.app.governance()?;
    let sink = Arc::downgrade(inner);
    let watch = governance
        .watch(move |snapshot| {
            let Some(inner) = sink.upgrade() else {
                return;
            };
            for answer in answers(&snapshot, Utc::now()) {
                inner.push(Update::Governance(Box::new(answer)));
            }
        })
        .await?;
    inner.hold(watch);
    inner.surfaces().governance = Some(Arc::clone(&governance));
    Ok(governance)
}

async fn carry(inner: &Arc<Inner>, call: GovernanceCall) -> Result<(), MobileError> {
    let governance = opened(inner).await?;
    match call {
        GovernanceCall::Read => governance.refresh().await,
        GovernanceCall::Older => governance.more().await,
    }
}

pub(super) async fn run(inner: &Arc<Inner>, call: GovernanceCall) {
    let Err(error) = carry(inner, call).await else {
        return;
    };
    let asked = match call {
        GovernanceCall::Read => GovernanceAsked::Read,
        GovernanceCall::Older => GovernanceAsked::Older,
    };
    let problem = error_problem(&error);
    let answer = GovernanceAnswer::Refused { asked, problem };
    inner.push(Update::Governance(Box::new(answer)));
}
