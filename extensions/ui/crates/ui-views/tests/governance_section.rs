// The Governance section drawn: its words in every language, its rows
// projected onto what the desktop page draws, and the session filter
// narrowing them to the session the window is on.

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use systemprompt_models::session::rules::Action;
use systemprompt_models::session::time::Ago;
use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_screens::destinations::DestinationAdmission;
use systemprompt_ui_sections::governance::{
    DecisionFilter, DecisionRow, GovernanceAnswer, GovernanceIntent, GovernancePort,
    GovernanceRead, GovernanceRequest, GovernanceState, Outcome, RuleLine, RuleSource, answer,
    dispatch,
};
use systemprompt_ui_views::components::locale::parity::assert_parity;
use systemprompt_ui_views::governance::cards::CardWords;
use systemprompt_ui_views::governance::{GovernanceFrame, PageLoad, drawn, narrow};
use systemprompt_ui_views::transcript::RowRef;

use crate::governance_host::line;

#[derive(Default)]
struct Host(GovernanceState);

impl GovernancePort for Host {
    fn governance(&mut self) -> &mut GovernanceState {
        &mut self.0
    }

    fn request(&mut self, _: GovernanceRequest) {}
}

fn noon() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 30, 12, 0, 0)
        .single()
        .expect("a valid instant")
}

fn decision(id: &str, outcome: Outcome, session: &str, minutes: i64) -> DecisionRow {
    DecisionRow {
        id: RowRef(id.to_owned()),
        tool: "bash".to_owned(),
        subject: format!("run {id}"),
        outcome,
        source: RuleSource::Instance,
        policy: None,
        reason: (outcome == Outcome::Denied).then(|| "blocked".to_owned()),
        at: noon() - TimeDelta::minutes(minutes),
        session: Some(RowRef(session.to_owned())),
        trace: None,
    }
}

fn read() -> Host {
    let mut host = Host::default();
    let read = GovernanceRead {
        rules: vec![RuleLine {
            id: RowRef("0.0".to_owned()),
            outcome: Outcome::Asked,
            permission: "bash".to_owned(),
            pattern: "git *".to_owned(),
            source: RuleSource::Project,
        }],
        decisions: vec![
            decision("a", Outcome::Denied, "one", 4),
            decision("b", Outcome::Allowed, "two", 90),
        ],
        more: false,
        at: noon(),
    };
    answer(&mut host, GovernanceAnswer::Read(Box::new(read)));
    host
}

fn frame(session: Option<&RowRef>) -> GovernanceFrame<'_> {
    GovernanceFrame {
        admission: DestinationAdmission::Admitted,
        line: line(SyncLine::Synced { ago: Ago::Hours(2) }),
        now: noon(),
        session,
        ask: false,
    }
}

#[test]
fn every_language_answers_every_card_word_with_the_same_placeholders() {
    assert_parity::<CardWords>();
}

#[test]
fn a_read_is_drawn_as_its_rules_and_decisions_with_their_ages() {
    let host = read();
    let model = drawn(&host.0, frame(None));
    assert_eq!(model.load, PageLoad::Ready);
    assert_eq!(model.applied.len(), 1);
    assert_eq!(model.applied[0].rule.action, Action::Ask);
    let ages: Vec<Ago> = model.decisions.iter().map(|d| d.ago).collect();
    assert_eq!(ages, vec![Ago::Minutes(4), Ago::Hours(1)]);
    assert_eq!(model.decisions[0].rule.action, Action::Deny);
}

#[test]
fn the_session_filter_keeps_only_the_open_sessions_decisions() {
    let mut host = read();
    dispatch(&mut host, GovernanceIntent::Show(DecisionFilter::Session));
    let own = RowRef("two".to_owned());
    let mut model = drawn(&host.0, frame(Some(&own)));
    narrow(&host.0, Some(&own), &mut model);
    let listed: Vec<&str> = model.decisions.iter().map(|d| d.id.0.as_str()).collect();
    assert_eq!(listed, vec!["b"]);
}

#[test]
fn before_a_read_answers_the_page_is_loading() {
    let host = Host::default();
    assert_eq!(drawn(&host.0, frame(None)).load, PageLoad::Loading);
}
