// What the host heard back, taken in: the queue, an answer taken and each
// refusal.

use systemprompt_ui_components::locale::Elapsed;
use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_sections::approvals::model::{QueueLoad, RequestFace};
use systemprompt_ui_sections::approvals::{
    ApprovalsAnswer as A, ApprovalsAsked, ApprovalsCapability, ApprovalsIntent as I,
    ApprovalsProblem, ApprovalsRequest as R, ApprovalsSay, QueueStanding, Verdict,
};

use super::{Fake, at, decided, queue, ticket_of, waiting, widening};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<ApprovalsSay>();
}

#[test]
fn the_load_follows_the_read() {
    let mut fake = Fake::default();
    assert_eq!(fake.state.load(), QueueLoad::Loading);
    assert!(matches!(
        fake.state.request(&at("a")).face,
        RequestFace::Loading
    ));
    fake.hear(A::Refused {
        asked: ApprovalsAsked::Read,
        problem: ApprovalsProblem::Unreachable,
    });
    assert_eq!(
        fake.state.load(),
        QueueLoad::Failed {
            cause: "The instance cannot be reached.".to_owned()
        }
    );
    fake.hear(A::Queue(Box::new(queue(vec![waiting("a")], Vec::new()))));
    assert_eq!(fake.state.load(), QueueLoad::Ready);
    assert_eq!(fake.state.waiting_count(), 1);
    let mut stale = queue(vec![waiting("a")], Vec::new());
    stale.standing = QueueStanding::Failing {
        problem: ApprovalsProblem::Unreachable,
        since: Some(Elapsed::Hours(1)),
    };
    fake.hear(A::Queue(Box::new(stale)));
    assert!(matches!(
        fake.state.load(),
        QueueLoad::Stale {
            since: Elapsed::Hours(1),
            ..
        }
    ));
}

#[test]
fn a_host_with_no_queue_is_a_stated_refusal() {
    let mut fake = Fake::default();
    fake.hear(A::Refused {
        asked: ApprovalsAsked::Read,
        problem: ApprovalsProblem::Withheld {
            capability: ApprovalsCapability::Queue,
        },
    });
    assert_eq!(
        fake.state.load(),
        QueueLoad::Refused {
            reason: "Reading the approvals is not available on this device yet.".to_owned()
        }
    );
}

#[test]
fn an_answer_taken_reads_the_queue_and_stays_in_flight_until_it_is_recorded() {
    let mut fake = Fake::read(vec![waiting("a")]);
    let asked = fake.press(I::Allow(at("a")));
    let ticket = ticket_of(&asked[0]).expect("a decision carries its ticket");
    assert_eq!(fake.hear(A::Decided(ticket)), [R::Read]);
    assert_eq!(fake.state.sending(&at("a")), Some(Verdict::Once));
    assert_eq!(fake.state.list().sending, [at("a")]);
    fake.hear(A::Queue(Box::new(queue(Vec::new(), vec![decided("a")]))));
    assert_eq!(fake.state.sending(&at("a")), None);
    assert!(matches!(
        fake.state.request(&at("a")).face,
        RequestFace::Decided(_)
    ));
}

#[test]
fn a_request_decided_elsewhere_closes_the_stages_open_on_it() {
    let mut fake = Fake::read(vec![widening("w"), waiting("a")]);
    fake.press(I::Allow(at("w")));
    fake.hear(A::Queue(Box::new(queue(vec![waiting("a")], Vec::new()))));
    assert_eq!(fake.state.confirm, None);
    fake.press(I::OpenReason(at("a")));
    fake.hear(A::Queue(Box::new(queue(Vec::new(), Vec::new()))));
    assert_eq!(fake.state.reasoning, None);
    assert!(matches!(
        fake.state.request(&at("a")).face,
        RequestFace::Gone
    ));
}

#[test]
fn a_refused_answer_from_the_host_rolls_back_by_its_ticket() {
    let mut fake = Fake::read(vec![waiting("a"), waiting("b")]);
    let first = fake.press(I::Allow(at("a")));
    fake.press(I::Deny(at("b")));
    let ticket = ticket_of(&first[0]).expect("a decision carries its ticket");
    fake.hear(A::Refused {
        asked: ApprovalsAsked::Decide(ticket),
        problem: ApprovalsProblem::Said("The session has ended.".to_owned()),
    });
    assert_eq!(fake.state.sending(&at("a")), None);
    assert_eq!(fake.state.sending(&at("b")), Some(Verdict::Deny));
    assert_eq!(
        fake.state.fault_for(&at("a")).map(ToString::to_string),
        Some("The session has ended.".to_owned())
    );
    fake.hear(A::Queue(Box::new(queue(vec![waiting("b")], Vec::new()))));
    assert_eq!(fake.state.fault, None);
}

#[test]
fn a_detail_the_host_cannot_open_is_stated_on_the_request() {
    let mut fake = Fake::read(vec![waiting("a")]);
    fake.press(I::Open(at("a")));
    fake.hear(A::Refused {
        asked: ApprovalsAsked::Detail(at("a")),
        problem: ApprovalsProblem::Withheld {
            capability: ApprovalsCapability::Detail,
        },
    });
    let RequestFace::Waiting(page) = fake.state.request(&at("a")).face else {
        panic!("the request is waiting");
    };
    assert_eq!(
        page.fault.as_deref(),
        Some("Opening a request is not available on this device yet.")
    );
}
