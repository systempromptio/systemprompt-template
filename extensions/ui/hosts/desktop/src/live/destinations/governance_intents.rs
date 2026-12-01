//! The Governance page's presses and its read: Retry, the sync's fix and
//! the instance applied to the live state, and the read carried out over
//! the user's and the project's settings files and the governor's log.

use chrono::Utc;
use std::io::ErrorKind;
use std::path::Path;
use systemprompt_engine::config::{Layout, Paths, Rule};
use systemprompt_harness::client::screen::governance::PolicySource;
use systemprompt_harness::client::screen::settings::parse_file;
use systemprompt_harness::governance::Governance;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::governance::GovernanceIntent;
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, Event, LiveApp, intents, work};
use super::governance::{
    GovernanceEffect, GovernanceEvent, GovernanceRead, ReadFailure, admission, admitted, is_open,
    line,
};

fn reread(app: &mut LiveApp) {
    let session = app.current().cloned();
    app.governance.begin(session.clone());
    let project = app.project.clone();
    app.push(Effect::Governance(GovernanceEffect::Read {
        session,
        project,
    }));
}

// Why: the detail shows the last read for the same session and reads
// again, so a decision taken since is drawn.
pub fn read(app: &mut LiveApp) {
    if !admitted(app) {
        return;
    }
    reread(app);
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
            GovernanceEvent::Read { session, result } => self.governance.settle(session, result),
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

// Why: the settings files are small and read where they lie; the decisions
// are the governor's in-memory log.
pub fn run(
    governance: &Governance,
    layout: &Layout,
    paths: &Paths,
    effect: GovernanceEffect,
) -> Event {
    let GovernanceEffect::Read { session, project } = effect;
    let result = layers(layout, paths, project.as_deref()).map(|layers| GovernanceRead {
        layers,
        decisions: session
            .as_ref()
            .map(|id| governance.decisions(id))
            .unwrap_or_default(),
        at: Utc::now(),
    });
    Event::Governance(GovernanceEvent::Read { session, result })
}
