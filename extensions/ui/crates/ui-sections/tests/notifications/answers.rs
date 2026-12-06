// What the host heard back, taken in: the feed, a mark kept, where an
// opened notice stands, the push line and each refusal.

use systemprompt_ui_components::locale::parity::assert_parity;
use systemprompt_ui_components::locale::{Elapsed, Locale};
use systemprompt_ui_sections::notifications::model::{FeedLoad, NoticeMark, NotificationOpening};
use systemprompt_ui_sections::notifications::{
    FeedStanding, MarkScope, NoticesProblem, NoticesSay, NotificationIntent as I,
    NotificationsAnswer as A, NotificationsAsked, NotificationsCapability, PushAsk, PushStanding,
    Retry, Stay,
};

use super::{Fake, at, feed, said};

#[test]
fn every_language_answers_every_key_with_the_same_placeholders() {
    assert_parity::<NoticesSay>();
}

#[test]
fn the_load_follows_the_read() {
    let mut fake = Fake::default();
    assert_eq!(fake.state.load(), FeedLoad::Loading);
    fake.hear(A::Refused {
        asked: NotificationsAsked::Read,
        problem: NoticesProblem::Unreachable,
    });
    assert_eq!(
        fake.state.load(),
        FeedLoad::Failed {
            cause: "The instance cannot be reached.".to_owned()
        }
    );
    fake.hear(A::Feed(Box::new(feed(&[]))));
    assert_eq!(fake.state.load(), FeedLoad::Empty);
    fake.hear(A::Feed(Box::new(feed(&[("a", true)]))));
    assert_eq!(fake.state.load(), FeedLoad::Ready);
    let mut failing = feed(&[("a", true)]);
    failing.standing = FeedStanding::Failing {
        problem: NoticesProblem::RateLimited,
        since: Some(Elapsed::Minutes(4)),
    };
    fake.hear(A::Feed(Box::new(failing)));
    assert!(matches!(
        fake.state.load(),
        FeedLoad::Stale {
            since: Elapsed::Minutes(4),
            ..
        }
    ));
    let mut closed = feed(&[("a", true)]);
    closed.standing = FeedStanding::Closed(NoticesProblem::NotServed);
    fake.hear(A::Feed(Box::new(closed)));
    assert_eq!(
        fake.state.load(),
        FeedLoad::Failed {
            cause: "This instance has no notifications feed.".to_owned()
        }
    );
}

#[test]
fn a_host_with_no_feed_is_a_stated_refusal() {
    let mut fake = Fake::default();
    fake.state.locale = Locale::Nl;
    fake.hear(A::Refused {
        asked: NotificationsAsked::Read,
        problem: NoticesProblem::Withheld {
            capability: NotificationsCapability::Feed,
        },
    });
    let FeedLoad::Refused { reason } = fake.state.load() else {
        panic!("a withheld feed is a refusal");
    };
    assert!(reason.contains("Meldingen lezen"));
}

#[test]
fn a_feed_that_holds_the_notice_read_settles_its_mark() {
    let mut fake = Fake::read(&[("a", true), ("b", true)]);
    fake.press(I::MarkRead(at("a")));
    fake.press(I::MarkRead(at("b")));
    fake.hear(A::Feed(Box::new(feed(&[("a", false), ("b", true)]))));
    assert_eq!(fake.mark("a"), NoticeMark::Settled);
    assert_eq!(fake.mark("b"), NoticeMark::Marking);
}

#[test]
fn a_kept_mark_settles_and_clears_the_last_refusal() {
    let mut fake = Fake::read(&[("a", true), ("b", true)]);
    fake.state.failed = Some(said("Earlier."));
    fake.press(I::MarkAllRead);
    fake.hear(A::Marked(MarkScope::All));
    assert_eq!(fake.mark("a"), NoticeMark::Settled);
    assert_eq!(fake.mark("b"), NoticeMark::Settled);
    assert_eq!(fake.state.failed, None);
    assert_eq!(fake.state.retry, None);
}

#[test]
fn older_notices_refused_are_retried_and_cleared_once_read() {
    let mut fake = Fake::read(&[("a", false)]);
    fake.hear(A::Refused {
        asked: NotificationsAsked::Older,
        problem: NoticesProblem::Unreachable,
    });
    assert_eq!(fake.state.retry, Some(Retry::Older));
    assert!(fake.state.inbox().action_failed.is_some());
    fake.state.retry = Some(Retry::Older);
    fake.hear(A::Older);
    assert_eq!(fake.state.retry, None);
    assert_eq!(fake.state.failed, None);
}

#[test]
fn an_opened_notice_says_where_opening_it_stands() {
    let mut fake = Fake::read(&[("a", true)]);
    fake.press(I::Open(at("a")));
    fake.hear(A::Stays {
        row: at("a"),
        stay: Stay::Elsewhere,
    });
    assert_eq!(fake.state.opening(), Some(NotificationOpening::Resolving));
    fake.hear(A::Marked(MarkScope::One(at("a"))));
    assert_eq!(
        fake.state.opening(),
        Some(NotificationOpening::Unavailable {
            destination: "a page on the instance".to_owned()
        })
    );
    fake.hear(A::Stays {
        row: at("a"),
        stay: Stay::Plain,
    });
    assert_eq!(fake.state.opening(), None);
    fake.hear(A::Stays {
        row: at("gone"),
        stay: Stay::Plain,
    });
    assert_eq!(fake.state.opening(), Some(NotificationOpening::Unknown));
}

#[test]
fn an_opened_notice_whose_mark_was_refused_shows_the_cause() {
    let mut fake = Fake::read(&[("a", true)]);
    fake.refuses = Some(said("Not now."));
    fake.press(I::Open(at("a")));
    fake.hear(A::Stays {
        row: at("a"),
        stay: Stay::Plain,
    });
    assert_eq!(
        fake.state.opening(),
        Some(NotificationOpening::Failed {
            cause: "Not now.".to_owned()
        })
    );
}

#[test]
fn the_push_line_is_what_the_device_last_said() {
    let mut fake = Fake::default();
    fake.hear(A::Push(Some(PushStanding::Ask)));
    assert_eq!(fake.state.push, Some(PushStanding::Ask));
    fake.hear(A::Refused {
        asked: NotificationsAsked::Push(PushAsk::Register),
        problem: said("The token was not taken."),
    });
    assert_eq!(
        fake.state.push,
        Some(PushStanding::Failed {
            problem: said("The token was not taken."),
            can_register: true,
        })
    );
    fake.hear(A::Push(None));
    assert_eq!(fake.state.inbox().push, None);
}

#[test]
fn a_refused_open_or_access_is_stated_over_the_feed() {
    let mut fake = Fake::read(&[("a", false)]);
    fake.hear(A::Refused {
        asked: NotificationsAsked::Access,
        problem: NoticesProblem::Withheld {
            capability: NotificationsCapability::Access,
        },
    });
    assert_eq!(
        fake.state.inbox().action_failed.as_deref(),
        Some("Asking for access is not available on this device yet.")
    );
    fake.hear(A::Refused {
        asked: NotificationsAsked::Open(at("a")),
        problem: NoticesProblem::Gone,
    });
    assert_eq!(fake.state.failed, Some(NoticesProblem::Gone));
}
