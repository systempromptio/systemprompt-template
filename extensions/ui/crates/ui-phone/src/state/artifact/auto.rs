//! A kept artifact refreshing on its own, the phone's way.
//!
//! When the conversation's listing opens a bound document whose binding asks
//! for `refresh: on_open` and whose data is older than its freshness (`manual`
//! never refreshes on its own), and the viewer allowed its connector on a
//! declared manifest, one call goes out with no approval. Nothing here asks for
//! or spends an approval; a read core does not serve leaves the row stale with
//! Refresh.

use chrono::Utc;
use systemprompt_artifact_wire::{Binding, KeptArtifact, Refresh};
use systemprompt_ui_sections::artifact::{Consent, Declared, LiveSource};
use systemprompt_ui_sections::row::RowRef;

use super::super::PhoneState;
use super::port::{call, context};
use crate::live::artifact::ArtifactCall;

const MS: i64 = 1000;

fn held_at(island: &KeptArtifact) -> Option<i64> {
    let at = island.refreshed_at.as_deref()?;
    chrono::DateTime::parse_from_rfc3339(at)
        .ok()
        .map(|t| t.timestamp_millis())
}

#[must_use]
pub fn due(island: &KeptArtifact, fresh_at: Option<i64>, now: i64) -> Option<&Binding> {
    let binding = island.binding.as_ref()?;
    if binding.freshness.refresh != Refresh::OnOpen {
        return None;
    }
    let max_age = i64::from(binding.freshness.max_age_seconds?);
    let older = fresh_at
        .or_else(|| held_at(island))
        .is_none_or(|at| at + max_age * MS <= now);
    older.then_some(binding)
}

// Why: once per document while the conversation stays open; entering it
// again clears the set.
pub(super) fn on_open(
    s: &mut PhoneState,
    (id, document): (&RowRef, &str),
    island: &KeptArtifact,
    open: (Option<&LiveSource>, Consent),
) {
    let allowed = open
        .0
        .is_some_and(|src| src.declared == Declared::Confirmed)
        && open.1 == Consent::Granted;
    if !allowed || s.artifacts.auto.contains(document) {
        return;
    }
    let fresh_at = s
        .artifacts
        .section
        .get(id)
        .and_then(|a| a.look.kept.live.stamp.as_ref())
        .map(|stamp| stamp.at_ms);
    let found = due(island, fresh_at, Utc::now().timestamp_millis())
        .and_then(|b| serde_json::to_string(b).ok());
    let Some(binding) = found else {
        return;
    };
    s.artifacts.auto.insert(document.to_owned());
    let held = context(s);
    call(
        s,
        ArtifactCall::AutoRefresh {
            id: id.clone(),
            document: document.to_owned(),
            binding,
            context: held,
        },
    );
}
