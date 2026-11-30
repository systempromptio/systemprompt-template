//! The notifications destination: listed as the manifest says, opened only
//! when admitted, its page's state read from the extension's feed, and a
//! refused mark drawn refused with a retry.

use systemprompt_harness::members::notifications::NotificationsHandle;
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::notifications::{NoticeMark, NotificationIntent};
use systemprompt_ui_views::transcript::RowRef;

use super::super::destinations::notifications::{self, ID, NoticeEffect, NoticeEvent};
use super::super::{Effect, Event, Page, intents};
use super::signed_in;

fn enabled(ids: &[&str]) -> Event {
    Event::Enabled(Some(ids.iter().map(|id| (*id).to_owned()).collect()))
}

#[test]
fn the_inbox_is_listed_only_once_a_manifest_has_said() {
    let mut app = signed_in();
    assert!(notifications::entry(&app).is_none());
    app.on(enabled(&["governance"]));
    let refused = notifications::entry(&app).unwrap_or_else(|| panic!("listed"));
    assert!(refused.unavailable.is_some());
    app.on(enabled(&["governance", ID]));
    let open = notifications::entry(&app).unwrap_or_else(|| panic!("listed"));
    assert!(open.unavailable.is_none());
    assert_eq!(open.count, None);
}

#[test]
fn a_destination_not_admitted_takes_no_press() {
    let mut app = signed_in();
    app.on(enabled(&["governance"]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert_ne!(app.page, Page::Destination(ID.to_owned()));
    assert!(app.take_effects().is_empty());
}

#[test]
fn opening_the_inbox_shows_it_and_asks_the_feed_for_what_is_new() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(notifications::is_open(&app));
    assert!(matches!(&app.take_effects()[..], [Effect::Notifications(NoticeEffect::Refresh)]));
    assert!(notifications::entry(&app).is_some_and(|d| d.selected));
}

#[test]
fn the_page_loads_until_the_feed_answers_and_names_a_withheld_feed() {
    let mut app = signed_in();
    assert_eq!(app.notices.load(chrono::Utc::now()), PageLoad::Loading);
    let withheld = NotificationsHandle::new().snapshot();
    app.on(Event::Notifications(NoticeEvent::Inbox(withheld)));
    assert!(matches!(app.notices.load(chrono::Utc::now()), PageLoad::Failed { .. }));
    assert_eq!(app.notices.unread(), 0);
}

#[test]
fn a_refused_mark_is_drawn_refused_and_retry_sends_it_again() {
    let mut app = signed_in();
    let row = RowRef("ntf_1".to_owned());
    app.notices.marks.push((row.clone(), NoticeMark::Marking));
    app.on(Event::Notifications(NoticeEvent::Marked {
        row: Some(row.clone()),
        result: Err("the instance refused the mark".to_owned()),
    }));
    assert_eq!(app.notices.mark(&row), NoticeMark::Refused);
    assert!(app.notices.action_failed.as_deref().is_some_and(|c| c.contains("refused")));
    notifications::intent(&mut app, NotificationIntent::RetryMark);
    assert!(app.notices.retry.is_none());
    assert_eq!(app.notices.mark(&row), NoticeMark::Settled);
}

#[test]
fn a_mark_the_instance_takes_settles_the_row() {
    let mut app = signed_in();
    let row = RowRef("ntf_2".to_owned());
    app.notices.marks.push((row.clone(), NoticeMark::Marking));
    app.on(Event::Notifications(NoticeEvent::Marked { row: None, result: Ok(()) }));
    assert_eq!(app.notices.mark(&row), NoticeMark::Settled);
    assert!(app.notices.action_failed.is_none());
}

#[test]
fn mark_all_with_nothing_unread_sends_nothing() {
    let mut app = signed_in();
    notifications::intent(&mut app, NotificationIntent::MarkAllRead);
    assert!(app.take_effects().is_empty());
}
