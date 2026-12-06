// Governance drawn from its section: the decisions grouped by day with
// their outcome, one opened on its own page, the filter chosen on a sheet,
// older decisions asked for once, and a refused or failed read said.

use systemprompt_ui_phone::state::governance::GovernanceCall;
use systemprompt_ui_phone::view::PAGE_TITLE_KEY;
use systemprompt_ui_phone::{Destination, Intent, Screen};
use systemprompt_ui_sections::governance::{
    DecisionFilter, GovernanceAnswer, GovernanceAsked, GovernanceCapability, GovernanceIntent,
    GovernanceProblem, answer,
};

use crate::scenes::governance::{governance, governance_loading, heard};
use crate::support::{
    COMPACT, REGULAR, assert_labelled, assert_touch, find, has, run, settle, signed_in, tap, words,
};

#[test]
fn the_drawer_opens_governance_which_reads_and_shows_it_is_loading() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    rt.update(|s, _| s.go(Destination::Governance));
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Governance);
    assert_eq!(
        rt.state.sent,
        vec![Intent::Governance(GovernanceCall::Read)]
    );
    assert!(has(&rt, "governance-loading"), "a skeleton while it reads");
    assert_eq!(
        find(&rt, PAGE_TITLE_KEY).label.as_deref(),
        Some("Governance")
    );
}

#[test]
fn the_decisions_are_grouped_by_day_with_their_outcome_and_touch_sized() {
    let rt = run(governance(), COMPACT, false);
    assert_touch(&rt);
    assert_labelled(&rt);
    let row = find(&rt, "decision-d2");
    let label = row.label.unwrap_or_default();
    assert!(
        label.contains("Denied") && label.contains("Bash"),
        "the row says its outcome and its call: {label}"
    );
    assert!(has(&rt, "decision-d2-outcome"), "the outcome is a chip");
    assert!(has(&rt, "governance-day-0-today"));
    assert!(has(&rt, "governance-day-1-yesterday"));
    assert!(!has(&rt, "governance-more"), "nothing older to ask for");
}

#[test]
fn a_decision_opens_on_its_own_page_and_back_closes_it() {
    let mut rt = run(governance(), COMPACT, false);
    tap(&mut rt, "decision-d2");
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Decision("d2".to_owned()));
    let said = words(&rt);
    for part in ["Bash", "rm -rf build", "secret_scan", "Denied"] {
        assert!(said.contains(part), "the decision says {part}: {said}");
    }
    assert_touch(&rt);
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Governance);
    assert!(rt.state.governance.opened.is_none());
}

#[test]
fn the_filter_is_chosen_on_a_sheet_and_narrows_the_list() {
    let mut rt = run(governance(), COMPACT, false);
    tap(&mut rt, "governance-filter");
    settle(&mut rt);
    assert!(rt.state.governance.choosing_filter);
    assert!(has(&rt, "governance-filters-denied"), "the sheet lists it");
    assert_touch(&rt);
    tap(&mut rt, "governance-filters-denied");
    settle(&mut rt);
    assert_eq!(rt.state.governance.filter, DecisionFilter::Denied);
    assert!(!rt.state.governance.choosing_filter, "choosing closes it");
    assert!(has(&rt, "decision-d2") && !has(&rt, "decision-d1"));
    rt.update(|s, _| s.governance_intent(GovernanceIntent::ChooseFilter));
    rt.update(|s, _| {
        assert!(s.back(), "back puts the sheet away first");
    });
    assert_eq!(rt.state.routes.top(), &Screen::Governance);
    assert!(!rt.state.governance.choosing_filter);
}

#[test]
fn older_decisions_are_asked_for_once() {
    let mut state = governance_loading();
    answer(&mut state, GovernanceAnswer::Read(Box::new(heard(true))));
    let mut rt = run(state, COMPACT, false);
    tap(&mut rt, "governance-more");
    tap(&mut rt, "governance-more");
    assert_eq!(
        rt.state.sent,
        vec![Intent::Governance(GovernanceCall::Older)],
        "one request while it is in flight"
    );
}

#[test]
fn a_withheld_read_says_why_and_a_failed_one_offers_a_retry() {
    let mut state = governance_loading();
    let problem = GovernanceProblem::Withheld {
        capability: GovernanceCapability::Decisions,
    };
    let asked = GovernanceAsked::Read;
    answer(&mut state, GovernanceAnswer::Refused { asked, problem });
    let rt = run(state, COMPACT, false);
    let refused = find(&rt, "governance-refused");
    assert!(
        refused.label.is_some_and(|l| !l.is_empty()),
        "the reason is said, never a blank page"
    );

    let mut state = governance_loading();
    let problem = GovernanceProblem::Unreachable;
    answer(&mut state, GovernanceAnswer::Refused { asked, problem });
    let mut rt = run(state, COMPACT, false);
    assert!(has(&rt, "governance-failed"));
    assert_touch(&rt);
    tap(&mut rt, "governance-retry");
    assert_eq!(
        rt.state.sent,
        vec![Intent::Governance(GovernanceCall::Read)]
    );
    assert!(has(&rt, "governance-loading"), "the retry reads again");
}

#[test]
fn stale_decisions_stay_listed_with_when_and_why_and_a_refresh() {
    let rt = run(
        crate::scenes::governance::governance_stale(),
        COMPACT,
        false,
    );
    assert!(has(&rt, "governance-stale") && has(&rt, "decision-d1"));
    assert_touch(&rt);
    assert_labelled(&rt);
}

#[test]
fn at_regular_a_decision_sits_beside_the_list() {
    let (mut state, _) = signed_in(REGULAR);
    state.routes.reset(Screen::Governance);
    answer(&mut state, GovernanceAnswer::Read(Box::new(heard(false))));
    state.governance_intent(GovernanceIntent::Open(
        systemprompt_ui_sections::row::RowRef("d1".to_owned()),
    ));
    let rt = run(state, REGULAR, false);
    assert!(has(&rt, "split-list") && has(&rt, "split-detail"));
    assert!(
        has(&rt, "decision-d2"),
        "the list stays beside the decision"
    );
}

#[test]
fn a_route_text_opens_governance() {
    let (mut state, _) = signed_in(COMPACT);
    assert!(state.open_route("governance"));
    assert_eq!(state.routes.top(), &Screen::Governance);
}

// The client's snapshot as the section hears it.
mod heard {
    use std::time::SystemTime;

    use chrono::Utc;
    use systemprompt_identifiers::{McpToolName, NativeSessionId};
    use systemprompt_mobile::{FeatureFault, FeaturePhase, GovernanceSnapshot};
    use systemprompt_models::bridge::governance_decisions::{
        DecisionVerdict, GovernanceDecisionView,
    };
    use systemprompt_ui_phone::bind::governance::answers;
    use systemprompt_ui_sections::governance::{
        GovernanceAnswer, GovernanceAsked, GovernanceProblem, Outcome,
    };

    fn snapshot(phase: FeaturePhase) -> GovernanceSnapshot {
        GovernanceSnapshot {
            phase,
            session: None,
            decisions: vec![GovernanceDecisionView {
                id: "gd_1".to_owned(),
                session_id: NativeSessionId::new("session-1"),
                tool_name: McpToolName::new("bash"),
                verdict: DecisionVerdict::Warn,
                policy: "rate_limit".to_owned(),
                reason: String::new(),
                trace_id: None,
                decided_at: Utc::now(),
            }],
            exhausted: false,
            refreshed_at: None,
        }
    }

    #[test]
    fn content_is_a_read_with_the_verdict_the_policy_and_whether_more_remain() {
        let heard = answers(&snapshot(FeaturePhase::Content), Utc::now());
        let [GovernanceAnswer::Read(read)] = &heard[..] else {
            panic!("one read: {heard:?}");
        };
        assert!(read.more, "not exhausted, so older remain");
        let row = &read.decisions[0];
        assert_eq!(row.outcome, Outcome::Warned);
        assert_eq!(row.policy.as_deref(), Some("rate_limit"));
        assert_eq!(row.reason, None, "an empty reason is no reason");
    }

    #[test]
    fn stale_keeps_the_rows_and_says_why_and_an_error_or_loading_keeps_nothing() {
        let fault = FeatureFault::PolicyDenied;
        let since = SystemTime::now();
        let stale = answers(&snapshot(FeaturePhase::Stale { since, fault }), Utc::now());
        assert!(matches!(
            &stale[..],
            [
                GovernanceAnswer::Read(_),
                GovernanceAnswer::Refused {
                    asked: GovernanceAsked::Read,
                    problem: GovernanceProblem::Policy
                }
            ]
        ));
        let fault = FeatureFault::CredentialRefused;
        let failed = answers(&snapshot(FeaturePhase::Error { fault }), Utc::now());
        assert!(matches!(
            &failed[..],
            [GovernanceAnswer::Refused {
                problem: GovernanceProblem::SignIn,
                ..
            }]
        ));
        assert_eq!(
            answers(&snapshot(FeaturePhase::Loading), Utc::now()).len(),
            0
        );
    }
}
