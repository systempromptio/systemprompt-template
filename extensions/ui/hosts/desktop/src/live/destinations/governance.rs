//! Governance as a destination: the open session's rules in force,
//!
//! layer by layer (the user's settings file, then the project's), and the
//! governor's recent decisions for it, read from the applied instance's
//! governor (core's `session_governance` reduces both).
//!
//! Listed in the sidebar while the instance admits the extension; one it does
//! not admit is listed disabled with its reason by [`super::sidebar`]; absent
//! while nothing has said. The page is the governance detail, drawn in the
//! working pane (`work::view`), with a decision opened alone over it.

use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use systemprompt_engine::config::Rule;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, ExtensionDestination,
};
use systemprompt_harness::client::screen::governance::{
    self as screen, DecisionRecord, InstanceName, RuleLayer, SyncLine, ago, session_governance,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::frame::Destination;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::{
    AppliedRule, DecisionFilter, DecisionsWide, GovernanceDetail, LastDecision, LiveLine, PageLoad,
    PolicySource,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{LiveApp, work};
pub use super::governance_intents::{follow_decided, intent, merged, read, run, show_decision};
use super::governance_list::listed;
pub use super::governance_list::{mark_open, narrow};

pub const ID: &str = "governance";
const LABEL: &str = "Governance";
const SIGNED_OUT: &str = "Not signed in";
const NO_PROJECT: &str = "No project";

/// What the Governance page asks the services to read: the rules in force
/// for the project and the governor's decisions for the open session.
#[derive(Debug, Clone)]
pub enum GovernanceEffect {
    Read {
        session: Option<SessionId>,
        project: Option<PathBuf>,
        // Why: the window's sessions, so the user's decisions across them
        // are read, each matched to the session it was taken in.
        known: Vec<SessionId>,
    },
}

/// Why the rules in force could not be read, naming the settings file.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReadFailure {
    #[error("the settings file {0} could not be read")]
    Unreadable(String),
    #[error("the settings file {0} does not hold valid permission rules")]
    Invalid(String),
}

/// One read: the rule layers in the order they apply, and the decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GovernanceRead {
    pub layers: Vec<(screen::PolicySource, Vec<Rule>)>,
    pub decisions: Vec<DecisionRecord>,
    pub at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub enum GovernanceEvent {
    Read {
        session: Option<SessionId>,
        result: Result<GovernanceRead, ReadFailure>,
    },
}

/// Governance as this window holds it: the session the read is for, the
/// last read that answered, and why the latest one failed.
#[derive(Debug, Clone, Default)]
pub struct GovernanceState {
    pub session: Option<SessionId>,
    pub read: Option<GovernanceRead>,
    pub failed: Option<ReadFailure>,
    // Why: the tool calls already seen decided, so a call is read for once
    // however many updates its part streams afterwards.
    pub decided_calls: HashSet<String>,
    // Why: the centre's table: what its search field holds, the search in
    // force and which decisions it lists.
    pub search: TextEdit,
    pub query: String,
    pub filter: DecisionFilter,
}

pub(super) const fn source(from: screen::PolicySource) -> PolicySource {
    match from {
        screen::PolicySource::Instance => PolicySource::Instance,
        screen::PolicySource::Organisation => PolicySource::Organisation,
        screen::PolicySource::User => PolicySource::User,
        screen::PolicySource::Project => PolicySource::Project,
        screen::PolicySource::Default => PolicySource::Default,
    }
}

impl GovernanceState {
    pub(in super::super) fn begin(&mut self, session: Option<SessionId>) {
        if self.session != session {
            self.read = None;
        }
        self.session = session;
        self.failed = None;
    }

    pub(in super::super) fn settle(
        &mut self,
        session: Option<&SessionId>,
        result: Result<GovernanceRead, ReadFailure>,
    ) {
        if session != self.session.as_ref() {
            return;
        }
        match result {
            Ok(read) => {
                self.read = Some(read);
                self.failed = None;
            },
            Err(failure) => self.failed = Some(failure),
        }
    }

    #[must_use]
    pub fn load(&self, now: DateTime<Utc>) -> PageLoad {
        match (&self.read, &self.failed) {
            (None, None) => PageLoad::Loading,
            (None, Some(failure)) => PageLoad::Failed {
                cause: failure.to_string(),
            },
            (Some(read), Some(failure)) => PageLoad::Stale {
                since: ago(read.at, now),
                cause: failure.to_string(),
            },
            (Some(read), None)
                if read.decisions.is_empty() && read.layers.iter().all(|(_, r)| r.is_empty()) =>
            {
                PageLoad::Empty
            },
            (Some(_), None) => PageLoad::Ready,
        }
    }

    #[must_use]
    pub fn model(
        &self,
        admission: DestinationAdmission,
        line: LiveLine,
        now: DateTime<Utc>,
    ) -> GovernanceDetail {
        let mut detail = GovernanceDetail {
            admission,
            load: self.load(now),
            line,
            applied: Vec::new(),
            decisions: Vec::new(),
            // Why: the instance offers no route to ask for access, so a
            // denial draws no Ask for access button (N13).
            ask: false,
            wide: DecisionsWide::default(),
        };
        let Some(read) = &self.read else {
            return detail;
        };
        let layers: Vec<RuleLayer<'_>> = read
            .layers
            .iter()
            .map(|(from, rules)| RuleLayer {
                source: *from,
                rules,
            })
            .collect();
        let held = self
            .session
            .as_ref()
            .map(|session| session_governance(session, &layers, &read.decisions, now));
        let Some(held) = held else {
            detail.applied = layers
                .iter()
                .enumerate()
                .flat_map(|(layer, set)| {
                    set.rules
                        .iter()
                        .enumerate()
                        .map(move |(index, rule)| AppliedRule {
                            id: RowRef(format!("{layer}.{index}")),
                            rule: rule.clone(),
                            source: source(set.source),
                        })
                })
                .collect();
            detail.decisions = listed(None, &read.decisions, now);
            return detail;
        };
        detail.line.last = held.last.map(|last| LastDecision {
            action: last.action,
            tool: last.tool,
            ago: last.ago,
        });
        detail.applied = held
            .applied
            .into_iter()
            .map(|a| AppliedRule {
                id: RowRef(a.id),
                rule: a.rule,
                source: source(a.source),
            })
            .collect();
        detail.decisions = listed(self.session.as_ref(), &read.decisions, now);
        detail
    }
}

pub fn admission(app: &LiveApp) -> DestinationAdmission {
    app.admissions
        .model()
        .entries
        .iter()
        .find(|e| e.destination == ExtensionDestination::Governance)
        .map_or(DestinationAdmission::Unstated, |e| e.admission)
}

#[must_use]
pub fn admitted(app: &LiveApp) -> bool {
    admission(app) == DestinationAdmission::Admitted
}

// Why: Governance shows in the working pane, its detail or a decision.
#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    work::shows(app, DestinationView::Governance)
}

// Why: the sidebar's entry while the instance admits governance; one it
// does not admit is listed disabled by the shared sidebar.
#[must_use]
pub fn entry(app: &LiveApp) -> Option<Destination> {
    if !admitted(app) {
        return None;
    }
    Some(Destination {
        id: ID.to_owned(),
        label: LABEL.to_owned(),
        icon: &kit_glyphs::SHIELD_CHECK,
        count: None,
        selected: is_open(app),
        unavailable: None,
    })
}

pub fn line(app: &LiveApp) -> LiveLine {
    let active = app.active_instance();
    let scope = app.project.as_deref().map_or_else(
        || NO_PROJECT.to_owned(),
        |p| {
            p.file_name().map_or_else(
                || p.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            )
        },
    );
    LiveLine {
        locale: app.locale,
        instance: active.as_ref().map_or_else(
            || InstanceName::Label(SIGNED_OUT.to_owned()),
            |row| row.name.clone(),
        ),
        sync: active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync),
        policy: PolicySource::Instance,
        scope,
        last: None,
    }
}
