//! The notifications destination: listed as the manifest says, opened only
//! when admitted, its page's state read from the extension's feed, and a
//! refused mark drawn refused with a retry.

use systemprompt_device_members::notifications::NotificationsHandle;
use systemprompt_ui_sections::notifications::{NotificationsOpened, Retry, Stay};
use systemprompt_ui_views::brain::brain_bindings;
use systemprompt_ui_views::components::theme::rune::edit::Mods;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent};
use systemprompt_ui_views::drive::drive_bindings;
use systemprompt_ui_views::frame::{FrameIntent, frame_commands};
use systemprompt_ui_views::governance::governance_bindings;
use systemprompt_ui_views::notifications::{
    FeedLoad, NoticeMark, NotificationIntent, NotificationOpening, notification_bindings,
};
use systemprompt_ui_views::settings::shortcut_groups_in;
use systemprompt_ui_views::transcript::{Binding, Reach, RowRef};

use super::super::destinations::notifications::{self, ID, NoticeEffect, NoticeEvent};
use super::super::destinations::{self};
use super::super::{Effect, Event, Page, intents};
use super::{failed, signed_in};

fn opened(id: &str) -> NotificationsOpened {
    NotificationsOpened {
        row: RowRef(id.to_owned()),
        stay: Stay::Plain,
    }
}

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
    assert!(!notifications::is_open(&app));
    assert!(
        app.take_effects()
            .iter()
            .all(|e| matches!(e, Effect::WakeToasts(_))),
        "only the toast that says why"
    );
    assert_eq!(app.toasts.queue.shown().len(), 1);
}

#[test]
fn opening_the_inbox_shows_it_and_asks_the_feed_for_what_is_new() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    assert!(notifications::is_open(&app));
    assert_eq!(
        app.page,
        Page::Section(systemprompt_ui_views::frame::work::DestinationView::Inbox),
        "the inbox takes the centre"
    );
    let effects = app.take_effects();
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Notifications(NoticeEffect::Refresh)))
    );
    assert!(notifications::entry(&app).is_some_and(|d| d.selected));
}

#[test]
fn the_page_loads_until_the_feed_answers_and_names_a_withheld_feed() {
    let mut app = signed_in();
    assert_eq!(app.notifications.load(), FeedLoad::Loading);
    let withheld = NotificationsHandle::new().snapshot();
    app.on(Event::Notifications(NoticeEvent::Inbox(withheld)));
    assert!(matches!(app.notifications.load(), FeedLoad::Failed { .. }));
    assert_eq!(app.notifications.unread(), 0);
}

#[test]
fn a_refused_mark_is_drawn_refused_and_retry_sends_it_again() {
    let mut app = signed_in();
    let row = RowRef("ntf_1".to_owned());
    app.notifications.set_mark(&row, NoticeMark::Marking);
    app.on(Event::Notifications(NoticeEvent::Marked {
        row: Some(row.clone()),
        result: Err(failed("the instance refused the mark")),
    }));
    assert_eq!(app.notifications.mark(&row), NoticeMark::Refused);
    assert!(
        app.notifications
            .inbox()
            .action_failed
            .is_some_and(|c| c.contains("refused"))
    );
    notifications::intent(&mut app, NotificationIntent::RetryMark);
    assert!(app.notifications.retry.is_none());
    assert_eq!(app.notifications.mark(&row), NoticeMark::Settled);
}

#[test]
fn a_mark_the_instance_takes_settles_the_row() {
    let mut app = signed_in();
    let row = RowRef("ntf_2".to_owned());
    app.notifications.set_mark(&row, NoticeMark::Marking);
    app.on(Event::Notifications(NoticeEvent::Marked {
        row: None,
        result: Ok(()),
    }));
    assert_eq!(app.notifications.mark(&row), NoticeMark::Settled);
    assert!(app.notifications.failed.is_none());
}

#[test]
fn mark_all_with_nothing_unread_sends_nothing() {
    let mut app = signed_in();
    notifications::intent(&mut app, NotificationIntent::MarkAllRead);
    assert_eq!(app.take_effects().len(), 0);
}

fn press(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        mods: Mods::default(),
    }
}

// Why: "Mod" is the platform's shortcut key, as the chord tables write it.
fn with_mod(letter: &str) -> KeyEvent {
    let mut mods = Mods {
        cmd: true,
        ..Mods::default()
    };
    if cfg!(target_os = "macos") {
        mods.logo = true;
    } else {
        mods.ctrl = true;
    }
    KeyEvent {
        key: Key::Text(letter.to_owned()),
        mods,
    }
}

fn chords<I>(table: &[Binding<I>]) -> Vec<&'static str> {
    table
        .iter()
        .filter_map(|b| match b.reach {
            Reach::Chord(keys) => Some(keys),
            Reach::Palette(_) => None,
        })
        .collect()
}

#[test]
fn the_inbox_keys_act_only_while_it_is_open() {
    let mut app = signed_in();
    app.on(enabled(&[ID]));
    app.take_effects();
    assert!(!destinations::page_key(&mut app, &with_mod("r")));
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    app.take_effects();
    assert!(destinations::page_key(&mut app, &with_mod("r")));
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Notifications(NoticeEffect::Refresh)]
    ));
    app.notifications.opening = Some(opened("ntf_9"));
    assert!(destinations::page_key(&mut app, &press(Key::Escape)));
    assert!(app.notifications.opening.is_none());
}

#[test]
fn a_failed_read_of_older_notices_is_drawn_and_retry_reads_again() {
    let mut app = signed_in();
    app.on(Event::Notifications(NoticeEvent::Older(Err(failed(
        "the instance could not be reached",
    )))));
    assert!(
        app.notifications
            .inbox()
            .action_failed
            .is_some_and(|c| c.contains("reached"))
    );
    assert_eq!(app.notifications.retry, Some(Retry::Older));
    notifications::intent(&mut app, NotificationIntent::RetryMark);
    assert!(matches!(
        &app.take_effects()[..],
        [Effect::Notifications(NoticeEffect::LoadOlder)]
    ));
    app.notifications.retry = Some(Retry::Older);
    app.on(Event::Notifications(NoticeEvent::Older(Ok(()))));
    assert!(app.notifications.failed.is_none());
    assert!(app.notifications.retry.is_none());
}

#[test]
fn an_opening_for_a_notice_the_feed_no_longer_holds_says_so_and_closes() {
    let mut app = signed_in();
    assert_eq!(app.notifications.opening(), None);
    app.notifications.opening = Some(opened("ntf_gone"));
    assert_eq!(
        app.notifications.opening(),
        Some(NotificationOpening::Unknown)
    );
    notifications::intent(&mut app, NotificationIntent::RetryOpening);
    assert_eq!(app.take_effects().len(), 0);
    notifications::intent(&mut app, NotificationIntent::CloseOpening);
    assert_eq!(app.notifications.opening(), None);
}

#[test]
fn no_page_key_takes_a_window_chord_and_drive_shares_only_like_keys_with_the_inbox() {
    let window: Vec<&str> = frame_commands().iter().filter_map(|c| c.keybind).collect();
    let pages = [
        chords(&brain_bindings()),
        chords(&drive_bindings()),
        chords(&governance_bindings()),
        chords(&notification_bindings()),
    ];
    // Why: Escape and Enter act on whatever is open, in the window and on
    // every page alike; only a chord of a page's own can collide.
    for keys in pages
        .iter()
        .flatten()
        .filter(|k| !matches!(**k, "Escape" | "Enter"))
    {
        assert!(!window.contains(keys), "{keys} is a window chord");
        assert!(
            !keys.starts_with("Mod+Shift+"),
            "{keys} is kept for the window's destinations"
        );
    }
    let inbox = chords(&notification_bindings());
    let mut shared: Vec<&str> = chords(&drive_bindings())
        .into_iter()
        .filter(|k| inbox.contains(k))
        .collect();
    shared.sort_unstable();
    assert_eq!(shared, vec!["Enter", "Escape", "Mod+R"]);
    let listed: Vec<&str> =
        shortcut_groups_in(systemprompt_ui_views::components::locale::Locale::En)
            .iter()
            .map(|g| g.title)
            .collect();
    assert!(listed.contains(&"Brain") && listed.contains(&"Drive"));
}
