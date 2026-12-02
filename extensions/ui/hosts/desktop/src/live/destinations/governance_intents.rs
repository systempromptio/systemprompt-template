//! The Governance page's presses and its read:
//!
//! Retry, the sync's fix and the instance applied to the live state, and the
//! read carried out over the user's and the project's settings files and the
//! governor's log.

use chrono::Utc;
use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::Path;
use systemprompt_engine::config::{Layout, Paths, Rule};
use systemprompt_engine::run::CallId;
use systemprompt_engine::store::{Change, PartBody, SessionId, ToolState};
use systemprompt_harness::client::screen::governance::{DecisionRecord, PolicySource};
use systemprompt_harness::client::screen::settings::parse_file;
use systemprompt_harness::governance::Governance;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::governance::{DecisionFilter, GovernanceIntent};
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, intents, work};

// Why: the most decisions one read asks the instance for; the detail draws a
// session's recent decisions, not its whole history.
const DECISIONS_READ: u32 = 100;
use super::governance::{
    GovernanceEffect, GovernanceEvent, GovernanceRead, ReadFailure, admission, admitted, is_open,
    line,
};

fn reread(app: &mut LiveApp) {
    let session = app.current().cloned();
    app.governance.begin(session.clone());
    let effect = read_effect(app, session);
    app.push(effect);
}

// Why: the read names the window's sessions, root and child, so the
// user's decisions are listed across them and not the open one's alone.
#[must_use]
pub fn read_effect(app: &LiveApp, session: Option<SessionId>) -> Effect {
    let known = app
        .sessions
        .roots()
        .iter()
        .flat_map(|root| std::iter::once(root).chain(app.sessions.children(&root.id)))
        .map(|s| s.id.clone())
        .collect();
    Effect::Governance(GovernanceEffect::Read {
        session,
        project: app.project.clone(),
        known,
    })
}

// Why: the detail shows the last read for the same session and reads
// again, so a decision taken since is drawn.
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    reread(app);
}

// Why: a decision opened in the pane from anywhere (a notice, a link) is
// drawn from a read, so arriving on one reads the rules and decisions for
// the open session rather than drawing an empty page.
pub fn show_decision(app: &mut LiveApp) {
    read(app);
}

// Why: a tool part leaving Pending is a call the governor decided; the
// page (or a decision it opened) reads again once for each batch holding a
// call not seen decided before, never once per streamed update.
pub fn follow_decided(app: &mut LiveApp, changes: &[Change]) {
    let mut fresh = false;
    for change in changes {
        if let Change::PartUpdated(part) = change
            && let PartBody::Tool { call_id, state, .. } = &part.body
            && !matches!(state.as_ref(), ToolState::Pending { .. })
        {
            fresh |= app
                .governance
                .decided_calls
                .insert(call_id.as_str().to_owned());
        }
    }
    if fresh && is_open(app) && admitted(app) {
        reread(app);
    }
}

// Why: an open page admitted again reads the rules afresh; one withdrawn
// draws why from the admission as it draws.
pub fn follow_admission(app: &mut LiveApp) {
    if is_open(app) && admitted(app) {
        reread(app);
    }
}

pub fn intent(app: &mut LiveApp, intent: GovernanceIntent) {
    tracing::debug!(surface = "governance", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    match intent {
        GovernanceIntent::FixSync(fix) => intents::frame(app, FrameIntent::FixSync(fix)),
        GovernanceIntent::OpenInstance => app.open_settings(Some(SettingsSection::Account)),
        GovernanceIntent::RetryLoad => reread(app),
        GovernanceIntent::OpenDecision(id) => open_decision(app, &id),
        // Why: a rule is written where Settings lists the permission rules.
        GovernanceIntent::OpenRule(_) | GovernanceIntent::OpenRules => {
            app.open_settings(Some(SettingsSection::Permissions));
        },
        // Why: the instance offers no access request route, so the page
        // draws no Ask for access and no key reaches it (N13).
        GovernanceIntent::AskForAccess(_) => {},
        GovernanceIntent::SearchDecisions => {
            app.governance.query = app.governance.search.text.trim().to_owned();
        },
        GovernanceIntent::ClearDecisionSearch => {
            app.governance.search.clear();
            app.governance.query.clear();
        },
        GovernanceIntent::ShowAllDecisions => app.governance.filter = DecisionFilter::All,
        GovernanceIntent::ShowAllowed => app.governance.filter = DecisionFilter::Allowed,
        GovernanceIntent::ShowDenied => app.governance.filter = DecisionFilter::Denied,
        GovernanceIntent::ShowThisSession => app.governance.filter = DecisionFilter::Session,
    }
}

// Why: a decision row opens that decision in the working pane, titled by
// the tool and what it was asked to do, as the row names it.
pub fn open_decision(app: &mut LiveApp, id: &RowRef) {
    let model = app.governance.model(admission(app), line(app), Utc::now());
    let Some(title) = model
        .decisions
        .iter()
        .find(|d| &d.id == id)
        .map(|d| format!("{} {}", d.tool, d.subject))
    else {
        return;
    };
    work::work(
        app,
        WorkIntent::Open(WorkSubject::Decision {
            id: id.0.clone(),
            title,
        }),
    );
}

impl LiveApp {
    pub(in super::super) fn on_governance(&mut self, event: GovernanceEvent) {
        match event {
            GovernanceEvent::Read { session, result } => {
                self.governance.settle(session.as_ref(), result);
            },
        }
    }
}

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
