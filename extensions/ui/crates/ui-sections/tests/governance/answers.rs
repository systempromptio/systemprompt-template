// What Governance does with what its host heard back.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::governance::{
    GovernanceAnswer as A, GovernanceAsked, GovernanceCapability, GovernanceIntent as I,
    GovernanceLoad, GovernanceProblem, GovernanceRequest as R, GovernanceState, Outcome,
};

use super::{Fake, at, decision, noon, read, three};

fn refused(asked: GovernanceAsked, problem: GovernanceProblem) -> A {
    A::Refused { asked, problem }
}

#[test]
fn the_load_follows_the_read() {
    let mut fake = Fake::default();
    assert_eq!(fake.state.load(), GovernanceLoad::Loading);
    fake.hear(A::Read(Box::new(read(Vec::new(), false))));
    assert_eq!(fake.state.load(), GovernanceLoad::Empty);
    fake.hear(A::Read(Box::new(read(three(), false))));
    assert_eq!(fake.state.load(), GovernanceLoad::Ready);
}

#[test]
fn a_failed_first_read_is_a_failure_and_a_later_one_leaves_the_rows_stale() {
    let mut fake = Fake::default();
    fake.hear(refused(
        GovernanceAsked::Read,
        GovernanceProblem::Unreachable,
    ));
    assert_eq!(
        fake.state.load(),
        GovernanceLoad::Failed {
            cause: "The instance cannot be reached.".to_owned()
        }
    );
    fake.hear(A::Read(Box::new(read(three(), false))));
    assert_eq!(fake.state.load(), GovernanceLoad::Ready);
    fake.hear(refused(
        GovernanceAsked::Read,
        GovernanceProblem::Unreadable(Some(502)),
    ));
    assert_eq!(
        fake.state.load(),
        GovernanceLoad::Stale {
            since: noon(),
            cause: "The instance answered 502.".to_owned()
        }
    );
    assert_eq!(fake.state.decisions().len(), 3);
}

#[test]
fn a_host_that_serves_no_decisions_reads_as_refused_with_the_reason() {
    let mut fake = Fake::default();
    let capability = GovernanceCapability::Decisions;
    fake.hear(refused(
        GovernanceAsked::Read,
        GovernanceProblem::Withheld { capability },
    ));
    assert_eq!(
        fake.state.load(),
        GovernanceLoad::Refused {
            reason: "Reading governance decisions is not available on this device yet.".to_owned()
        }
    );
}

#[test]
fn a_read_settles_older_and_closes_a_decision_it_no_longer_lists() {
    let mut fake = Fake::read(three(), true);
    fake.press(I::More);
    fake.press(I::Open(at("c")));
    let heard = fake.hear(A::Read(Box::new(read(
        vec![decision("a", "Read", Outcome::Allowed, "one")],
        false,
    ))));
    assert_eq!(heard, [R::Close]);
    assert_eq!(fake.state.opened, None);
    assert!(!fake.state.reading_older);
    assert!(!fake.state.more());
}

#[test]
fn a_refused_older_read_is_said_and_can_be_asked_again() {
    let mut fake = Fake::read(three(), true);
    fake.press(I::More);
    fake.hear(refused(GovernanceAsked::Older, GovernanceProblem::Limit));
    assert!(!fake.state.reading_older);
    assert_eq!(fake.state.notice, Some(GovernanceProblem::Limit));
    assert_eq!(fake.state.load(), GovernanceLoad::Ready);
    assert_eq!(fake.press(I::More), [R::Older]);
    assert_eq!(fake.state.notice, None);
}

#[test]
fn another_scope_drops_what_was_read() {
    let mut fake = Fake::read(three(), false);
    fake.state.failed = Some(GovernanceProblem::Unreachable);
    fake.hear(A::Rescoped);
    assert_eq!(fake.state.load(), GovernanceLoad::Loading);
}

#[test]
fn every_problem_is_said_in_every_language() {
    let problems = [
        GovernanceProblem::SignIn,
        GovernanceProblem::Forbidden,
        GovernanceProblem::Policy,
        GovernanceProblem::NotServed,
        GovernanceProblem::Limit,
        GovernanceProblem::TooOld,
        GovernanceProblem::Unreachable,
        GovernanceProblem::Unreadable(None),
        GovernanceProblem::Unreadable(Some(500)),
        GovernanceProblem::SettingsUnreadable("a.json".to_owned()),
        GovernanceProblem::SettingsInvalid("a.json".to_owned()),
        GovernanceProblem::Withheld {
            capability: GovernanceCapability::Rules,
        },
    ];
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        for problem in &problems {
            let said = problem.text(locale);
            assert!(
                !said.is_empty() && !said.contains("{{"),
                "{problem:?} in {locale:?}: {said}"
            );
        }
    }
    let _ = GovernanceState::default();
}
