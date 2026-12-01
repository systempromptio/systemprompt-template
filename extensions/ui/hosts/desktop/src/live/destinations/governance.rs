//! Governance as a destination: the open session's rules in force, layer by
//! layer (the user's settings file, then the project's), and the governor's
//! recent decisions for it, read from the applied instance's governor
//! (core's `session_governance` reduces both). Listed in the sidebar while
//! the instance admits the extension; one it does not admit is listed
//! disabled with its reason by [`super::sidebar`]; absent while nothing has
//! said. The page is the governance detail the views draw in the inspector,
//! drawn here in the main area.

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use systemprompt_engine::config::Rule;
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::destinations::{DestinationAdmission, ExtensionDestination};
use systemprompt_harness::client::screen::governance::{
    self as screen, DecisionRecord, InstanceName, RuleLayer, SyncLine, ago, session_governance,
};
use systemprompt_ui_views::components::glyphs as kit_glyphs;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col};
use systemprompt_ui_views::components::typography;
use systemprompt_ui_views::frame::{Destination, SizeClass};
use systemprompt_ui_views::governance::{
    AppliedRule, GovernanceDetail, GovernorDecision, LastDecision, LiveLine, PageLoad, PolicySource, detail,
    muted_line,
};
use systemprompt_ui_views::transcript::RowRef;

pub use super::governance_intents::{intent, open, run};
use super::super::{LiveApp, Page};

pub const ID: &str = "governance";
const LABEL: &str = "Governance";
const SIGNED_OUT: &str = "Not signed in";
const NO_PROJECT: &str = "No project";
const NO_SESSION: &str = "No session open";
const UNTITLED: &str = "Untitled session";

/// What the Governance page asks the services to read: the rules in force
/// for the project and the governor's decisions for the open session.
#[derive(Debug, Clone)]
pub enum GovernanceEffect {
    Read { session: Option<SessionId>, project: Option<PathBuf> },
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
    Read { session: Option<SessionId>, result: Result<GovernanceRead, ReadFailure> },
}

/// Governance as this window holds it: the session the read is for, the
/// last read that answered, and why the latest one failed.
#[derive(Debug, Clone, Default)]
pub struct GovernanceState {
    pub session: Option<SessionId>,
    pub read: Option<GovernanceRead>,
    pub failed: Option<ReadFailure>,
}

const fn source(from: screen::PolicySource) -> PolicySource {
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

    pub(in super::super) fn settle(&mut self, session: Option<SessionId>, result: Result<GovernanceRead, ReadFailure>) {
        if session != self.session {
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
            (None, Some(failure)) => PageLoad::Failed { cause: failure.to_string() },
            (Some(read), Some(failure)) => PageLoad::Stale { since: ago(read.at, now), cause: failure.to_string() },
            (Some(read), None) if read.decisions.is_empty() && read.layers.iter().all(|(_, r)| r.is_empty()) => {
                PageLoad::Empty
            },
            (Some(_), None) => PageLoad::Ready,
        }
    }

    #[must_use]
    pub fn model(&self, admission: DestinationAdmission, line: LiveLine, now: DateTime<Utc>) -> GovernanceDetail {
        let mut detail = GovernanceDetail {
            admission,
            load: self.load(now),
            line,
            applied: Vec::new(),
            decisions: Vec::new(),
            // Why: the instance offers no route to ask for access, so a
            // denial draws no Ask for access button (N13).
            ask: false,
        };
        let Some(read) = &self.read else {
            return detail;
        };
        let layers: Vec<RuleLayer<'_>> = read
            .layers
            .iter()
            .map(|(from, rules)| RuleLayer { source: *from, rules })
            .collect();
        let held = self.session.as_ref().map(|session| session_governance(session, &layers, &read.decisions, now));
        let Some(held) = held else {
            detail.applied = layers
                .iter()
                .enumerate()
                .flat_map(|(layer, set)| {
                    set.rules.iter().enumerate().map(move |(index, rule)| AppliedRule {
                        id: RowRef(format!("{layer}.{index}")),
                        rule: rule.clone(),
                        source: source(set.source),
                    })
                })
                .collect();
            return detail;
        };
        detail.line.last = held.last.map(|last| LastDecision { action: last.action, tool: last.tool, ago: last.ago });
        detail.applied = held
            .applied
            .into_iter()
            .map(|a| AppliedRule { id: RowRef(a.id), rule: a.rule, source: source(a.source) })
            .collect();
        detail.decisions = held
            .decisions
            .into_iter()
            .map(|d| GovernorDecision {
                id: RowRef(d.id),
                tool: d.tool,
                subject: d.subject,
                rule: d.rule,
                source: source(d.source),
                ago: d.ago,
            })
            .collect();
        detail
    }
}

pub(crate) fn admission(app: &LiveApp) -> DestinationAdmission {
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

#[must_use]
pub fn is_open(app: &LiveApp) -> bool {
    matches!(&app.page, Page::Destination(id) if id == ID)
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

pub(crate) fn line(app: &LiveApp) -> LiveLine {
    let active = app.active_instance();
    let scope = app.project.as_deref().map_or_else(
        || NO_PROJECT.to_owned(),
        |p| p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned()),
    );
    LiveLine {
        instance: active
            .as_ref()
            .map_or_else(|| InstanceName::Label(SIGNED_OUT.to_owned()), |row| row.name.clone()),
        sync: active.as_ref().map_or(SyncLine::SignedOut, |row| row.sync),
        policy: PolicySource::Instance,
        scope,
        last: None,
    }
}

// Why: the heading names the session the page reads; with none open it is
// the page's own name, and a line under it says no session is open.
#[must_use]
pub fn heading(app: &LiveApp) -> String {
    let Some(id) = app.governance.session.as_ref() else {
        return LABEL.to_owned();
    };
    let title = app
        .sessions
        .get(id)
        .map(|s| s.title.trim().to_owned())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| UNTITLED.to_owned());
    format!("{LABEL}: {title}")
}

#[must_use]
pub fn page(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> Option<El> {
    if !is_open(app) {
        return None;
    }
    let s = &t.layout.space;
    let model = app.governance.model(admission(app), line(app), Utc::now());
    let title = typography::section_title(t, size, heading(app)).key("governance-title").level(1);
    let none = app
        .governance
        .session
        .is_none()
        .then(|| muted_line(t, "governance-no-session", NO_SESSION, size));
    let head = col().key("governance-head").w_full().px(s.md).pt(s.md).gap(s.xs).child(title).children(none);
    Some(col().key("governance-page").w_full().child(head).child(detail(t, &model, size, intent)))
}
