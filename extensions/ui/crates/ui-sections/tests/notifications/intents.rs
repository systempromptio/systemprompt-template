// Every press of the inbox: what it draws at once and what it asks the host.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_sections::notifications::model::{NoticeMark, PushBanner};
use systemprompt_ui_sections::notifications::{
    InboxEntry, MarkScope, NoticesProblem, NotificationIntent as I, NotificationsCapability,
    NotificationsOpened, NotificationsRequest as R, PushAsk, PushStanding, Retry, Stay, enter,
};

use super::{Fake, at, said};

#[test]
fn entering_reads_the_feed_and_starts_one_watch() {
    let mut fake = Fake::read(&[("a", true)]);
    fake.state.opening = Some(NotificationsOpened {
        row: at("a"),
        stay: Stay::Plain,
    });
    enter(&mut fake, Locale::Fr);
    assert_eq!(std::mem::take(&mut fake.asked), [R::Read, R::Watch]);
    assert_eq!(fake.state.locale, Locale::Fr);
    assert_eq!(fake.state.opening, None);
    enter(&mut fake, Locale::Fr);
    assert_eq!(fake.asked, [R::Read]);
}

#[test]
fn opening_an_unread_notice_marks_it_then_asks_where_it_leads() {
    let mut fake = Fake::read(&[("a", true), ("b", false)]);
    let asked = fake.press(I::Open(at("a")));
    assert_eq!(asked, [R::Mark(MarkScope::One(at("a"))), R::Open(at("a"))]);
    assert_eq!(fake.mark("a"), NoticeMark::Marking);
    assert_eq!(fake.state.unread(), 0);
    assert_eq!(fake.press(I::Open(at("b"))), [R::Open(at("b"))]);
}

#[test]
fn a_mark_in_flight_is_not_sent_twice_and_a_read_notice_is_not_marked() {
    let mut fake = Fake::read(&[("a", true), ("b", false)]);
    assert_eq!(
        fake.press(I::MarkRead(at("a"))),
        [R::Mark(MarkScope::One(at("a")))]
    );
    assert_eq!(fake.press(I::MarkRead(at("a"))), []);
    assert_eq!(fake.press(I::MarkRead(at("b"))), []);
    assert_eq!(fake.press(I::MarkRead(at("nowhere"))), []);
}

#[test]
fn mark_all_draws_every_unread_notice_read_and_asks_once() {
    let mut fake = Fake::read(&[("a", true), ("b", true), ("c", false)]);
    assert_eq!(fake.press(I::MarkAllRead), [R::Mark(MarkScope::All)]);
    assert_eq!(fake.mark("a"), NoticeMark::Marking);
    assert_eq!(fake.mark("b"), NoticeMark::Marking);
    assert_eq!(fake.mark("c"), NoticeMark::Settled);
    assert_eq!(fake.state.unread(), 0);
    let mut read = Fake::read(&[("c", false)]);
    assert_eq!(read.press(I::MarkAllRead), []);
}

#[test]
fn a_refused_mark_rolls_the_row_back_with_its_reason_and_retry_sends_it_again() {
    let mut fake = Fake::read(&[("a", true)]);
    fake.refuses = Some(said("The instance said no."));
    fake.press(I::MarkRead(at("a")));
    assert_eq!(fake.mark("a"), NoticeMark::Refused);
    assert_eq!(fake.state.unread(), 1);
    assert_eq!(
        fake.state.inbox().action_failed.as_deref(),
        Some("The instance said no.")
    );
    assert_eq!(fake.state.retry, Some(Retry::Mark(MarkScope::One(at("a")))));
    fake.refuses = None;
    assert_eq!(fake.press(I::RetryMark), [R::Mark(MarkScope::One(at("a")))]);
    assert_eq!(fake.mark("a"), NoticeMark::Marking);
    assert_eq!(fake.press(I::RetryMark), []);
}

#[test]
fn a_refused_mark_all_rolls_every_row_back_and_retry_marks_all_again() {
    let mut fake = Fake::read(&[("a", true), ("b", true)]);
    fake.refuses = Some(NoticesProblem::Unreachable);
    fake.press(I::MarkAllRead);
    assert_eq!(fake.mark("a"), NoticeMark::Refused);
    assert_eq!(fake.mark("b"), NoticeMark::Refused);
    assert_eq!(fake.state.retry, Some(Retry::Mark(MarkScope::All)));
    fake.refuses = None;
    assert_eq!(fake.press(I::RetryMark), [R::Mark(MarkScope::All)]);
    assert_eq!(fake.mark("b"), NoticeMark::Marking);
}

#[test]
fn refresh_and_load_more_ask_the_host() {
    let mut fake = Fake::default();
    fake.state.read_failed = Some(NoticesProblem::Unreachable);
    assert_eq!(fake.press(I::Refresh), [R::Read]);
    assert_eq!(fake.state.read_failed, None);
    assert_eq!(fake.press(I::LoadMore), [R::Older]);
    assert_eq!(fake.press(I::AskForAccess), [R::AskAccess]);
}

#[test]
fn the_opened_notice_retries_its_refused_mark_and_closes() {
    let mut fake = Fake::read(&[("a", true)]);
    fake.refuses = Some(said("No."));
    fake.press(I::Open(at("a")));
    fake.state.opening = Some(NotificationsOpened {
        row: at("a"),
        stay: Stay::Elsewhere,
    });
    fake.refuses = None;
    assert_eq!(
        fake.press(I::RetryOpening),
        [R::Mark(MarkScope::One(at("a")))]
    );
    assert_eq!(fake.state.retry, None);
    assert_eq!(fake.press(I::RetryOpening), []);
    assert_eq!(fake.press(I::CloseOpening), [R::Close]);
    assert_eq!(fake.state.opening, None);
}

#[test]
fn each_push_press_asks_the_device_and_register_is_drawn_in_flight() {
    let mut fake = Fake::default();
    assert_eq!(fake.press(I::AllowPush), [R::Push(PushAsk::Allow)]);
    assert_eq!(fake.state.push, None);
    assert_eq!(
        fake.press(I::OpenPushSettings),
        [R::Push(PushAsk::Settings)]
    );
    assert_eq!(fake.press(I::RevokePush), [R::Push(PushAsk::Revoke)]);
    assert_eq!(fake.press(I::RegisterPush), [R::Push(PushAsk::Register)]);
    assert_eq!(fake.state.push, Some(PushStanding::Registering));
    assert_eq!(fake.state.inbox().push, Some(PushBanner::Registering));
}

#[test]
fn a_host_without_push_refuses_and_the_line_states_the_reason() {
    let mut fake = Fake {
        refuses: Some(NoticesProblem::Withheld {
            capability: NotificationsCapability::Push,
        }),
        ..Fake::default()
    };
    fake.press(I::RegisterPush);
    assert_eq!(
        fake.state.inbox().push,
        Some(PushBanner::Failed {
            cause: "Push notifications is not available on this device yet.".to_owned(),
            can_register: true,
        })
    );
}

#[test]
fn a_reference_a_notice_names_is_handed_to_the_host_as_it_is() {
    let mut fake = Fake::read(&[("a", true)]);
    let named = systemprompt_ui_components::reference::Reference::Group("#launch".to_owned());
    assert_eq!(
        fake.press(I::OpenReference(named.clone())),
        [R::Reference(named)]
    );
    assert_eq!(fake.mark("a"), NoticeMark::Settled);
}

fn by_victor(fake: &mut Fake) {
    if let Some(feed) = fake.state.feed.as_mut() {
        for notice in &mut feed.notices {
            notice.from.actor = Some(systemprompt_ui_sections::notifications::Actor {
                key: "victor".to_owned(),
                name: "Victor".to_owned(),
                agent: false,
            });
        }
    }
}

#[test]
fn marking_a_group_read_marks_each_unread_notice_in_it() {
    let mut fake = Fake::read(&[("a", true), ("b", false), ("c", true)]);
    by_victor(&mut fake);
    let key = match fake.state.inbox().entries().first() {
        Some(InboxEntry::Group(g)) => g.key.clone(),
        _ => panic!("one actor's notices are one group"),
    };
    let asked = fake.press(I::MarkGroupRead(key.clone()));
    assert_eq!(
        asked,
        [
            R::Mark(MarkScope::One(at("a"))),
            R::Mark(MarkScope::One(at("c"))),
        ]
    );
    assert_eq!(fake.mark("a"), NoticeMark::Marking);
    assert_eq!(fake.press(I::ToggleGroup(key.clone())), []);
    assert!(fake.state.inbox().expanded(&key));
    fake.press(I::ToggleGroup(key.clone()));
    assert!(!fake.state.inbox().expanded(&key));
}

#[test]
fn the_filter_and_hide_read_are_held_by_the_section() {
    use systemprompt_ui_sections::notifications::{InboxFilter, NoticeSource};
    let mut fake = Fake::read(&[("a", true), ("b", false)]);
    assert!(!fake.state.hides_read());
    fake.press(I::Filter(InboxFilter::Unread));
    assert_eq!(fake.state.inbox().entries().len(), 1);
    fake.press(I::Filter(InboxFilter::All));
    fake.press(I::ToggleHideRead);
    assert!(fake.state.hides_read());
    assert_eq!(fake.state.inbox().entries().len(), 1);
    fake.press(I::ToggleSource(NoticeSource::Crm));
    assert_eq!(fake.state.inbox().entries(), Vec::<InboxEntry>::new());
    fake.press(I::ToggleSource(NoticeSource::Crm));
    assert_eq!(fake.state.inbox().picked, Vec::<NoticeSource>::new());
}

#[test]
fn read_rows_hide_by_default_once_everything_is_read() {
    let fake = Fake::read(&[("a", false), ("b", false)]);
    assert!(fake.state.hides_read());
    assert_eq!(fake.state.inbox().entries(), Vec::<InboxEntry>::new());
}
