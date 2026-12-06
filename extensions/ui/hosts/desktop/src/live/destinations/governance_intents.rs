//! The Governance page's presses and what its reads answered:
//!
//! the sync's fix and the instance applied to the live state, every other
//! press handed to the section, and a read begun, then settled into the
//! section's rows.

use systemprompt_engine::store::{Change, SessionId};
use systemprompt_models::session::{PartBody, ToolState};
use systemprompt_ui_sections::governance::{
    DecisionFilter, GovernanceAnswer, GovernanceAsked, GovernanceIntent as Asks, GovernanceProblem,
    answer, dispatch,
};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::frame::work::{WorkIntent, WorkSubject};
use systemprompt_ui_views::governance::GovernanceIntent;
use systemprompt_ui_views::settings::SettingsSection;
use systemprompt_ui_views::transcript::RowRef;

use super::super::{Effect, LiveApp, intents, work};
use super::governance::{
    GovernanceEffect, GovernanceEvent, GovernanceRead, ReadFailure, admitted, is_open,
};
use super::governance_list::rows;

fn reread(app: &mut LiveApp) {
    dispatch(app, Asks::Refresh);
}

// Why: a read is for one session; what was read for another is dropped
// before the next answers.
pub fn begin(app: &mut LiveApp, session: Option<SessionId>) {
    if app.governance.session != session {
        app.governance.read = None;
        answer(app, GovernanceAnswer::Rescoped);
    }
    app.governance.session = session;
    app.governance.failed = None;
}

fn problem(failure: &ReadFailure) -> GovernanceProblem {
    match failure {
        ReadFailure::Unreadable(file) => GovernanceProblem::SettingsUnreadable(file.clone()),
        ReadFailure::Invalid(file) => GovernanceProblem::SettingsInvalid(file.clone()),
    }
}

// Why: a read that answered for the session the window is still on is
// handed to the section as its rows, or as why it failed.
pub fn settle(
    app: &mut LiveApp,
    session: Option<&SessionId>,
    result: Result<GovernanceRead, ReadFailure>,
) {
    if session != app.governance.session.as_ref() {
        return;
    }
    match result {
        Ok(read) => {
            let heard = rows(session, &read);
            app.governance.read = Some(read);
            app.governance.failed = None;
            answer(app, GovernanceAnswer::Read(Box::new(heard)));
        },
        Err(failure) => {
            let problem = problem(&failure);
            app.governance.failed = Some(failure);
            let asked = GovernanceAsked::Read;
            answer(app, GovernanceAnswer::Refused { asked, problem });
        },
    }
}

// Why: the section's read carried out: for the open session, in the app's
// language, over the settings files and the governor's log.
pub(super) fn read_now(app: &mut LiveApp) {
    let session = app.current().cloned();
    begin(app, session.clone());
    app.governance.section.locale = app.locale;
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

// Why: the line's presses are the frame's; every other press is the
// section's, which asks this window for what it needs.
pub fn intent(app: &mut LiveApp, intent: GovernanceIntent) {
    tracing::debug!(surface = "governance", intent = ?std::mem::discriminant(&intent), "a press reaches the host");
    let asked = match intent {
        GovernanceIntent::FixSync(fix) => return intents::frame(app, FrameIntent::FixSync(fix)),
        GovernanceIntent::OpenInstance => {
            return app.open_settings(Some(SettingsSection::Account));
        },
        GovernanceIntent::RetryLoad => Asks::Refresh,
        GovernanceIntent::OpenDecision(id) => Asks::Open(id),
        GovernanceIntent::OpenRule(id) => Asks::OpenRule(id),
        GovernanceIntent::OpenRules => Asks::OpenRules,
        GovernanceIntent::AskForAccess(id) => Asks::AskAccess(id),
        GovernanceIntent::SearchDecisions => Asks::Search,
        GovernanceIntent::ClearDecisionSearch => Asks::ClearSearch,
        GovernanceIntent::ShowAllDecisions => Asks::Show(DecisionFilter::All),
        GovernanceIntent::ShowAllowed => Asks::Show(DecisionFilter::Allowed),
        GovernanceIntent::ShowDenied => Asks::Show(DecisionFilter::Denied),
        GovernanceIntent::ShowThisSession => Asks::Show(DecisionFilter::Session),
    };
    dispatch(app, asked);
}

// Why: a decision row opens that decision in the working pane, titled by
// the tool and what it was asked to do, as the row names it.
pub fn open_decision(app: &mut LiveApp, id: &RowRef) {
    let Some(title) = app
        .governance
        .section
        .decision(id)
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
            GovernanceEvent::Read { session, result } => settle(self, session.as_ref(), result),
        }
    }
}
