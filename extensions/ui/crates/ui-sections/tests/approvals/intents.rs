// Every press on the queue and on a request: what it draws at once and what
// it asks the host.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_sections::approvals::model::{RequestFace, WaitingApproval};
use systemprompt_ui_sections::approvals::{
    ApprovalFeel, ApprovalsIntent as I, ApprovalsProblem, ApprovalsRequest as R, Verdict, enter,
};

use super::{Fake, at, ticket_of, waiting, widening};

fn decide(asked: &[R]) -> (Verdict, Option<String>) {
    match asked {
        [
            R::Decide {
                verdict, reason, ..
            },
        ] => (*verdict, reason.clone()),
        other => panic!("one decision was expected, not {other:?}"),
    }
}

#[test]
fn entering_reads_the_queue_and_starts_one_watch() {
    let mut fake = Fake::default();
    enter(&mut fake, Locale::Es);
    assert_eq!(std::mem::take(&mut fake.asked), [R::Read, R::Watch]);
    assert_eq!(fake.state.locale, Locale::Es);
    enter(&mut fake, Locale::Es);
    assert_eq!(fake.asked, [R::Read]);
}

#[test]
fn opening_and_closing_a_request_tell_the_host() {
    let mut fake = Fake::read(vec![waiting("a")]);
    assert_eq!(fake.press(I::Open(at("a"))), [R::Detail(at("a"))]);
    assert_eq!(fake.state.opened, Some(at("a")));
    assert_eq!(fake.press(I::Close), [R::Close]);
    assert_eq!(fake.state.opened, None);
    fake.state.read_failed = Some(ApprovalsProblem::Unreachable);
    assert_eq!(fake.press(I::Refresh), [R::Read]);
    assert_eq!(fake.state.read_failed, None);
}

#[test]
fn allow_once_is_drawn_in_flight_and_sent_once() {
    let mut fake = Fake::read(vec![waiting("a")]);
    let asked = fake.press(I::Allow(at("a")));
    assert_eq!(decide(&asked), (Verdict::Once, None));
    assert_eq!(fake.state.sending(&at("a")), Some(Verdict::Once));
    assert_eq!(fake.state.take_feels(), [ApprovalFeel::Commit]);
    assert_eq!(fake.press(I::Allow(at("a"))), []);
    assert_eq!(fake.press(I::Deny(at("a"))), []);
    assert_eq!(fake.press(I::Allow(at("nowhere"))), []);
}

#[test]
fn a_lasting_allow_is_sent_as_such_and_never_for_a_widening_call() {
    let mut fake = Fake::read(vec![waiting("a"), widening("w")]);
    let asked = fake.press(I::AllowLasting(at("a")));
    assert_eq!(decide(&asked), (Verdict::Lasting, None));
    assert_eq!(fake.press(I::AllowLasting(at("w"))), []);
}

#[test]
fn a_lasting_allow_the_host_does_not_offer_is_never_sent() {
    let once_only = WaitingApproval {
        lasting_offered: false,
        ..waiting("d")
    };
    let mut fake = Fake::read(vec![once_only]);
    assert_eq!(fake.press(I::AllowLasting(at("d"))), []);
    assert_eq!(fake.state.sending(&at("d")), None);
    let asked = fake.press(I::Allow(at("d")));
    assert_eq!(decide(&asked), (Verdict::Once, None));
}

#[test]
fn an_allow_that_widens_the_sandbox_asks_once_more() {
    let mut fake = Fake::read(vec![widening("w")]);
    assert_eq!(fake.press(I::Allow(at("w"))), []);
    assert_eq!(fake.state.confirm, Some(at("w")));
    assert_eq!(fake.state.take_feels(), [ApprovalFeel::Snap]);
    let RequestFace::Waiting(page) = fake.state.request(&at("w")).face else {
        panic!("the request is waiting");
    };
    assert!(page.confirming);
    assert_eq!(fake.press(I::CancelWiden), []);
    assert_eq!(fake.state.confirm, None);
    assert_eq!(fake.press(I::ConfirmWiden(at("w"))), []);
    fake.press(I::Allow(at("w")));
    let asked = fake.press(I::ConfirmWiden(at("w")));
    assert_eq!(decide(&asked), (Verdict::Once, None));
    assert_eq!(fake.state.confirm, None);
}

#[test]
fn a_denial_takes_the_reason_typed_while_its_stage_is_open() {
    let mut fake = Fake::read(vec![waiting("a"), waiting("b")]);
    let plain = fake.press(I::Deny(at("b")));
    assert_eq!(decide(&plain), (Verdict::Deny, None));
    assert_eq!(fake.state.take_feels(), [ApprovalFeel::Deny]);
    fake.press(I::OpenReason(at("a")));
    assert_eq!(fake.state.reasoning, Some(at("a")));
    fake.state.reason = TextEdit::new("  Use the staging bucket.  ");
    let asked = fake.press(I::Deny(at("a")));
    assert_eq!(
        decide(&asked),
        (Verdict::Deny, Some("Use the staging bucket.".to_owned()))
    );
    assert_eq!(fake.state.reasoning, None);
    assert_eq!(fake.state.reason.text, "");
}

#[test]
fn the_reason_stage_closes_without_sending() {
    let mut fake = Fake::read(vec![waiting("a")]);
    fake.press(I::OpenReason(at("a")));
    fake.state.reason = TextEdit::new("Typed");
    assert_eq!(fake.press(I::CancelReason), []);
    assert_eq!(fake.state.reasoning, None);
    assert_eq!(fake.state.reason.text, "");
    fake.press(I::OpenReason(at("nowhere")));
    assert_eq!(fake.state.reasoning, None);
}

#[test]
fn a_refused_answer_rolls_the_request_back_with_its_reason() {
    let mut fake = Fake::read(vec![waiting("a")]);
    fake.refuses = Some(ApprovalsProblem::Lapsed);
    let asked = fake.press(I::Allow(at("a")));
    assert!(ticket_of(&asked[0]).is_some());
    assert_eq!(fake.state.sending(&at("a")), None);
    assert_eq!(
        fake.state.take_feels(),
        [ApprovalFeel::Commit, ApprovalFeel::Refused]
    );
    let RequestFace::Waiting(page) = fake.state.request(&at("a")).face else {
        panic!("the request is waiting again");
    };
    assert_eq!(
        page.fault.as_deref(),
        Some("This request was already answered or has lapsed.")
    );
    fake.refuses = None;
    let again = fake.press(I::Allow(at("a")));
    assert_eq!(decide(&again), (Verdict::Once, None));
    assert_eq!(fake.state.fault, None);
}
