//! A kept artifact refreshing on its own: when its chat's listing opens a
//! bound document whose binding asks for `refresh: on_open` and whose data is
//! older than the binding's freshness (`manual` never refreshes on its own),
//! and the viewer has allowed its connector on a declared manifest, the host
//! asks for it once through the no-approval call. Nothing here asks for or
//! spends an approval; a read core does not serve leaves the row stale with
//! Refresh.

use systemprompt_artifact_wire::{Binding, KeptArtifact, Refresh};
use systemprompt_ui_sections::artifact::{Consent, Declared, LiveSource};
use systemprompt_ui_sections::row::RowRef;

use super::super::super::{Effect, LiveApp};
use super::{KeptEffect, KeptFx, LiveJob, LiveStep, now_ms};

const MS: i64 = 1000;

fn held_at(island: &KeptArtifact) -> Option<i64> {
    let at = island.refreshed_at.as_deref()?;
    chrono::DateTime::parse_from_rfc3339(at)
        .ok()
        .map(|t| t.timestamp_millis())
}

#[must_use]
pub(crate) fn due(island: &KeptArtifact, fresh_at: Option<i64>, now: i64) -> Option<Binding> {
    let binding = island.binding.as_ref()?;
    if binding.freshness.refresh != Refresh::OnOpen {
        return None;
    }
    let max_age = i64::from(binding.freshness.max_age_seconds?);
    let older = fresh_at
        .or_else(|| held_at(island))
        .is_none_or(|at| at + max_age * MS <= now);
    older.then(|| binding.clone())
}

#[must_use]
pub(crate) fn allowed(source: Option<&LiveSource>, consent: Consent) -> bool {
    source.is_some_and(|s| s.declared == Declared::Confirmed) && consent == Consent::Granted
}

// Why: once per document while the chat stays open; the listing that opens
// the chat again clears the set.
pub(crate) fn wanted(
    app: &mut LiveApp,
    document: &str,
    island: &KeptArtifact,
    open: (Option<&LiveSource>, Consent),
) -> Option<Binding> {
    if !allowed(open.0, open.1) || app.kept.auto.contains(document) {
        return None;
    }
    let fresh_at = app.kept.live.get(document).map(|f| f.stamp.at_ms);
    let binding = due(island, fresh_at, now_ms())?;
    app.kept.auto.insert(document.to_owned());
    Some(binding)
}

pub(crate) fn refresh(app: &mut LiveApp, row: RowRef, document: String, binding: Binding) {
    let job = LiveJob {
        row,
        document,
        context: super::requests::chat_context(app),
        context_name: super::requests::context_name(app),
        step: LiveStep::AutoRefresh(binding),
    };
    app.push(Effect::Kept(KeptFx(KeptEffect::Live(Box::new(job)))));
}
