//! Governance as a destination: the open session's rules in force,
//!
//! layer by layer (the user's settings file, then the project's), and the
//! governor's recent decisions for it, read from the applied instance's
//! governor.
//!
//! Listed in the sidebar while the instance admits the extension; one it does
//! not admit is listed disabled with its reason by [`super::sidebar`]; absent
//! while nothing has said. The page is the Governance section's, which this
//! window hosts ([`super::governance_port`]): drawn in the working pane
//! (`work::view`), with a decision opened alone over it.

use std::collections::HashSet;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::destinations::{
    DestinationAdmission, ExtensionDestination,
};
use systemprompt_harness::client::screen::governance::{
    self as screen, DecisionRecord, InstanceName, SyncLine,
};
use systemprompt_models::session::rules::Rule;
use systemprompt_ui_sections::governance as section;
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::frame::Destination;
use systemprompt_ui_views::frame::work::DestinationView;
use systemprompt_ui_views::governance::{
    GovernanceDetail, GovernanceFrame, LiveLine, PageLoad, PolicySource, drawn, page_load,
};
use systemprompt_ui_views::transcript::RowRef;

use super::super::{LiveApp, work};
pub use super::governance_intents::{begin, follow_decided, intent, read, settle, show_decision};
pub use super::governance_read::{merged, run};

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

pub(super) const fn source(from: screen::PolicySource) -> section::RuleSource {
    match from {
        screen::PolicySource::Instance => section::RuleSource::Instance,
        screen::PolicySource::Organisation => section::RuleSource::Organisation,
        screen::PolicySource::User => section::RuleSource::User,
        screen::PolicySource::Project => section::RuleSource::Project,
        screen::PolicySource::Default => section::RuleSource::Default,
    }
}

/// What the window holds for Governance besides the section: the session
/// the read is for, the last read that answered as the governor and the
/// settings files gave it, and why the latest one failed.
#[derive(Debug, Clone, Default)]
pub struct GovernanceState {
    pub session: Option<SessionId>,
    pub read: Option<GovernanceRead>,
    pub failed: Option<ReadFailure>,
    // Why: the tool calls already seen decided, so a call is read for once
    // however many updates its part streams afterwards.
    pub decided_calls: HashSet<String>,
    // Why: Governance as its section holds it; this window is its host.
    pub section: section::GovernanceState,
}

pub(super) fn session_row(session: &SessionId) -> RowRef {
    RowRef(session.to_string())
}

impl GovernanceState {
    #[must_use]
    pub fn load(&self, now: DateTime<Utc>) -> PageLoad {
        page_load(&self.section, now)
    }

    // Why: the section's read as the pane and the centre draw it, around
    // the frame's own facts.
    #[must_use]
    pub fn model(
        &self,
        admission: DestinationAdmission,
        line: LiveLine,
        now: DateTime<Utc>,
    ) -> GovernanceDetail {
        let own = self.session.as_ref().map(session_row);
        drawn(
            &self.section,
            GovernanceFrame {
                admission,
                line,
                now,
                session: own.as_ref(),
                // Why: the instance offers no route to ask for access, so a
                // denial draws no Ask for access button (N13).
                ask: false,
            },
        )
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
