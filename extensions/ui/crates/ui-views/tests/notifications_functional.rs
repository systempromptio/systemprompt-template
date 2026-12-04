use systemprompt_ui_views::components::locale::Elapsed;
use systemprompt_ui_views::components::theme::rune::{ElementInfo, Key, Runtime};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::notifications::{FeedLoad, INBOX_KEY, NotificationIntent};

use crate::notifications_host::{InboxApp, model, view};
use crate::views_support::{BRAND, REGULAR, find, focused, has, press, read, run};

const SMALL: (f32, f32) = (1000.0, 700.0);

fn ready() -> InboxApp {
    InboxApp::new(BRAND, false, SizeClass::Regular)
}

fn with(load: FeedLoad) -> InboxApp {
    let mut app = ready();
    app.model = model(load);
    app
}

fn tab_to(rt: &mut Runtime<InboxApp>, key: &str) {
    for _ in 0..30 {
        if focused(rt).as_deref() == Some(key) {
            break;
        }
        press(rt, Key::Tab);
    }
    assert_eq!(focused(rt).as_deref(), Some(key));
}

fn card_of(all: &[ElementInfo], index: usize) -> Option<usize> {
    let mut at = all[index].parent;
    while let Some(p) = at {
        if all[p].key.as_deref().is_some_and(|k| k.ends_with("-card")) {
            return Some(p);
        }
        at = all[p].parent;
    }
    None
}

#[test]
fn inbox_page_has_its_title_and_main_region() {
    let rt = run(ready(), view, REGULAR, false);
    assert!(has(&rt, INBOX_KEY));
    let title = find(&rt, "inbox-title");
    assert_eq!(title.role, "heading");
    assert_eq!(title.label.as_deref(), Some("Inbox"));
    assert_eq!(find(&rt, "inbox-body").role, "region");
}

#[test]
fn inbox_mark_all_read_is_reached_and_pressed_by_keyboard() {
    {
        let key = Key::Text(" ".into());
        let mut rt = run(ready(), view, REGULAR, false);
        tab_to(&mut rt, "mark-all");
        press(&mut rt, key);
        rt.frame(0.0);
        assert!(read(&mut rt, |a| a
            .intents
            .contains(&NotificationIntent::MarkAllRead)));
    }
}

#[test]
fn inbox_retry_is_reached_and_pressed_by_keyboard_when_failed() {
    let failed = with(FeedLoad::Failed {
        cause: "The inbox did not answer".to_owned(),
    });
    let mut rt = run(failed, view, REGULAR, false);
    tab_to(&mut rt, "inbox-retry");
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |a| a
        .intents
        .contains(&NotificationIntent::Refresh)));
}

#[test]
fn inbox_nothing_is_wider_than_its_card_or_a_small_window() {
    let stale = FeedLoad::Stale {
        since: Elapsed::Minutes(5),
        cause: "The instance could not be reached.".to_owned(),
    };
    let failed = FeedLoad::Failed {
        cause: "The inbox did not answer".to_owned(),
    };
    for load in [
        FeedLoad::Ready,
        FeedLoad::Empty,
        FeedLoad::Loading,
        stale,
        failed,
    ] {
        let rt = run(with(load), view, SMALL, false);
        let all = rt.elements();
        for (i, e) in all.iter().enumerate().filter(|(_, e)| !e.exiting) {
            assert!(
                e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= SMALL.0 + 0.5,
                "{:?} {:?}",
                e.key,
                e.rect
            );
            if let Some(card) = card_of(&all, i) {
                let c = all[card].rect;
                assert!(
                    e.rect[0] >= c[0] - 0.5 && e.rect[0] + e.rect[2] <= c[0] + c[2] + 0.5,
                    "{:?} leaves {:?}",
                    e.key,
                    all[card].key
                );
            }
        }
    }
}

#[test]
fn inbox_focus_moves_to_the_expected_notice_row() {
    let mut rt = run(ready(), view, SMALL, false);
    tab_to(&mut rt, "notice-n1");
    let row = find(&rt, "notice-n1");
    assert!(row.focused && row.focusable);
    assert!(!find(&rt, "notice-n2").focused);
    press(&mut rt, Key::Tab);
    assert_ne!(focused(&rt).as_deref(), Some("notice-n1"));
}

#[test]
fn inbox_empty_and_failed_states_render_their_designed_state() {
    let rt = run(with(FeedLoad::Empty), view, REGULAR, false);
    let empty = find(&rt, "inbox-empty");
    assert_eq!(empty.role, "status");
    assert_eq!(empty.label.as_deref(), Some("You are all caught up."));
    assert!(has(&rt, "inbox-empty-title") && !has(&rt, "notice-n1"));
    let failed = with(FeedLoad::Failed {
        cause: "The inbox did not answer".to_owned(),
    });
    let rt = run(failed, view, REGULAR, false);
    assert!(has(&rt, "inbox-failed") && has(&rt, "inbox-retry"));
    assert!(!has(&rt, "notice-n1") && !has(&rt, "mark-all"));
}
