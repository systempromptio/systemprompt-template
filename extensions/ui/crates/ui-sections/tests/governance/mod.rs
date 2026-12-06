// Governance's reducer under a recording port: every request the section
// hands its host is kept in order, and nothing is carried out.

mod answers;
mod intents;

use chrono::{DateTime, TimeZone, Utc};
use systemprompt_ui_sections::governance::{
    DecisionRow, GovernanceAnswer, GovernanceAsked, GovernanceIntent, GovernancePort,
    GovernanceProblem, GovernanceRead, GovernanceRequest, GovernanceState, Outcome, RuleSource,
    answer, dispatch,
};
use systemprompt_ui_sections::row::RowRef;

#[derive(Debug, Default)]
pub(crate) struct Fake {
    pub state: GovernanceState,
    pub asked: Vec<GovernanceRequest>,
    // A host that refuses the rules and an access ask from inside the
    // request, as one that cannot serve them does.
    pub refuses: Option<GovernanceProblem>,
}

impl GovernancePort for Fake {
    fn governance(&mut self) -> &mut GovernanceState {
        &mut self.state
    }

    fn request(&mut self, request: GovernanceRequest) {
        let asked = match &request {
            GovernanceRequest::Rules(_) => Some(GovernanceAsked::Rules),
            GovernanceRequest::AskAccess(_) => Some(GovernanceAsked::Access),
            _ => None,
        };
        self.asked.push(request);
        if let Some((problem, asked)) = self.refuses.clone().zip(asked) {
            answer(self, GovernanceAnswer::Refused { asked, problem });
        }
    }
}

impl Fake {
    // A section whose first read answered with these decisions.
    pub(crate) fn read(decisions: Vec<DecisionRow>, more: bool) -> Self {
        let mut fake = Self::default();
        fake.hear(GovernanceAnswer::Read(Box::new(read(decisions, more))));
        fake
    }

    pub(crate) fn press(&mut self, intent: GovernanceIntent) -> Vec<GovernanceRequest> {
        dispatch(self, intent);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn hear(&mut self, heard: GovernanceAnswer) -> Vec<GovernanceRequest> {
        answer(self, heard);
        std::mem::take(&mut self.asked)
    }

    pub(crate) fn listed(&self, own: Option<&str>) -> Vec<String> {
        let own = own.map(at);
        self.state
            .listed(own.as_ref())
            .into_iter()
            .map(|d| d.id.0.clone())
            .collect()
    }
}

pub(crate) fn at(id: &str) -> RowRef {
    RowRef(id.to_owned())
}

pub(crate) fn noon() -> DateTime<Utc> {
    Utc.timestamp_opt(1_780_000_000, 0)
        .single()
        .unwrap_or_default()
}

pub(crate) fn decision(id: &str, tool: &str, outcome: Outcome, session: &str) -> DecisionRow {
    DecisionRow {
        id: at(id),
        tool: tool.to_owned(),
        subject: format!("src/{id}.rs"),
        outcome,
        source: RuleSource::Instance,
        policy: None,
        reason: None,
        at: noon(),
        session: Some(at(session)),
        trace: None,
    }
}

pub(crate) fn read(decisions: Vec<DecisionRow>, more: bool) -> GovernanceRead {
    GovernanceRead {
        rules: Vec::new(),
        decisions,
        more,
        at: noon(),
    }
}

pub(crate) fn three() -> Vec<DecisionRow> {
    vec![
        decision("a", "Read", Outcome::Allowed, "one"),
        decision("b", "Bash", Outcome::Denied, "one"),
        decision("c", "Write", Outcome::Warned, "two"),
    ]
}
