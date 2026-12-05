//! The Governance read carried out: the user's and the project's settings
//! files where they lie, and the instance's record of the decisions merged
//! with the governor's in-memory log.

use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;

use chrono::Utc;
use systemprompt_engine::config::{Layout, Paths};
use systemprompt_engine::run::CallId;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::governance::{DecisionRecord, PolicySource};
use systemprompt_harness::client::screen::settings::parse_file;
use systemprompt_harness::governance::Governance;
use systemprompt_models::session::rules::Rule;

use super::super::Event;
use super::governance::{GovernanceEffect, GovernanceEvent, GovernanceRead, ReadFailure};

// Why: the most decisions one read asks the instance for; the detail draws a
// session's recent decisions, not its whole history.
const DECISIONS_READ: u32 = 100;

// Why: a settings file that does not exist sets no rules.
fn file_rules(path: &Path, home: &Path) -> Result<Vec<Rule>, ReadFailure> {
    let shown = path.display().to_string();
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            tracing::warn!(%error, path = %shown, "a settings file could not be read");
            return Err(ReadFailure::Unreadable(shown));
        },
    };
    let rules = parse_file(&text, home).map_err(|error| {
        tracing::warn!(%error, path = %shown, "a settings file holds no valid rules");
        ReadFailure::Invalid(shown)
    })?;
    Ok(rules.entries.into_iter().map(|entry| entry.rule).collect())
}

fn layers(
    layout: &Layout,
    paths: &Paths,
    project: Option<&Path>,
) -> Result<Vec<(PolicySource, Vec<Rule>)>, ReadFailure> {
    let mut held = vec![(
        PolicySource::User,
        file_rules(&layout.global_settings(paths), &paths.home)?,
    )];
    if let Some(dir) = project {
        let mut rules = Vec::new();
        for file in layout.project_settings(dir) {
            rules.extend(file_rules(&file, &paths.home)?);
        }
        held.push((PolicySource::Project, rules));
    }
    Ok(held)
}

// Why: the instance's record is the decisions' source of truth, so they
// outlive a relaunch; the governor's in-memory log adds only what the
// instance has not recorded yet (a call keyed the same, or decided after the
// newest row it returned), oldest first as the log keeps them.
#[must_use]
pub fn merged(remote: Vec<DecisionRecord>, local: Vec<DecisionRecord>) -> Vec<DecisionRecord> {
    let newest = remote.iter().map(|r| r.at).max();
    let mut calls: HashSet<CallId> = HashSet::new();
    // Why: the instance can answer one call twice (read for two sessions, or
    // a retried hook); a call is listed once, at its newest decision.
    let mut remote = remote;
    remote.sort_by_key(|r| std::cmp::Reverse(r.at));
    remote.retain(|r| calls.insert(r.call.clone()));
    let mut all = remote;
    all.extend(
        local
            .into_iter()
            .filter(|l| !calls.contains(&l.call) && newest.is_none_or(|n| l.at > n)),
    );
    all.sort_by_key(|r| r.at);
    all
}

async fn decisions(
    governance: &Governance,
    open: Option<&SessionId>,
    known: &[SessionId],
) -> Vec<DecisionRecord> {
    let mut sessions = known.to_vec();
    if let Some(id) = open.filter(|id| !known.contains(id)) {
        sessions.push(id.clone());
    }
    let local: Vec<DecisionRecord> = sessions
        .iter()
        .flat_map(|id| governance.decisions(id))
        .collect();
    match governance
        .instance_user_decisions(&sessions, DECISIONS_READ)
        .await
    {
        Ok(remote) => merged(remote, local),
        Err(error) => {
            tracing::warn!(%error, "the instance's decisions could not be read; the local log stands");
            local
        },
    }
}

// Why: the settings files are small and read where they lie; the decisions
// are the instance's record merged with the governor's in-memory log.
pub async fn run(
    governance: &Governance,
    layout: &Layout,
    paths: &Paths,
    effect: GovernanceEffect,
) -> Event {
    let GovernanceEffect::Read {
        session,
        project,
        known,
    } = effect;
    let held = decisions(governance, session.as_ref(), &known).await;
    let result = layers(layout, paths, project.as_deref()).map(|layers| GovernanceRead {
        layers,
        decisions: held,
        at: Utc::now(),
    });
    Event::Governance(GovernanceEvent::Read { session, result })
}
