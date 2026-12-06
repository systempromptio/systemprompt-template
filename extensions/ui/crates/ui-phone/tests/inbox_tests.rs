// The inbox drawn from its section: unread rows marked and counted, a
// notice opened on its own page and marked read on the way, the empty and
// loading states, a refused mark with its retry, older notices, and the
// line about notifications on this phone.

use systemprompt_ui_phone::view::{MARK_ALL_READ_KEY, PAGE_TITLE_KEY};
use systemprompt_ui_phone::{Effect, Intent, PhoneState, PushPermission, Screen};
use systemprompt_ui_sections::notifications::model::NoticeMark;
use systemprompt_ui_sections::notifications::{
    MarkScope, NoticesProblem, NotificationsAnswer, NotificationsAsked, PushStanding, answer,
};
use systemprompt_ui_sections::row::RowRef;

use crate::support::{
    COMPACT, assert_touch, find, has, notice, run, settle, signed_in, tap, with_inbox, words,
};

fn inbox() -> PhoneState {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    with_inbox(
        &mut state,
        vec![
            notice("n1", "Run finished", "Fix the build finished", 3, true),
            notice(
                "n2",
                "Mentioned you",
                "ada: can you look at this",
                80,
                false,
            ),
        ],
    );
    state
}

#[test]
fn an_unread_notice_is_marked_and_the_header_offers_mark_all() {
    let mut rt = run(inbox(), COMPACT, false);
    let row = find(&rt, "notice-n1");
    assert_touch(&rt);
    let label = row.label.unwrap_or_default();
    assert!(
        label.contains("Unread") && label.contains("Fix the build"),
        "{label}"
    );
    assert!(
        has(&rt, "inbox-day-Today"),
        "the notices are grouped by day"
    );
    let mark = find(&rt, MARK_ALL_READ_KEY).rect;
    let title = find(&rt, PAGE_TITLE_KEY).rect;
    assert!(
        mark[1] < row.rect[1] && mark[0] > title[0],
        "mark all as read is the header's trailing action: {mark:?}"
    );
    tap(&mut rt, MARK_ALL_READ_KEY);
    assert_eq!(rt.state.sent, vec![Intent::MarkAllRead]);
    assert_eq!(rt.state.unread_notices(), 0, "drawn read at once");
    assert!(!has(&rt, MARK_ALL_READ_KEY));
}

#[test]
fn a_notice_opens_on_its_own_page_marked_read_on_the_way() {
    let mut rt = run(inbox(), COMPACT, false);
    tap(&mut rt, "notice-n1");
    settle(&mut rt);
    assert_eq!(rt.state.sent, vec![Intent::MarkRead("n1".to_owned())]);
    assert_eq!(rt.state.routes.top(), &Screen::Notice("n1".to_owned()));
    for key in ["notice-card", "notice-title", "notice-body", "notice-when"] {
        assert!(has(&rt, key), "the notice has {key}");
    }
    assert_eq!(
        rt.state.notifications.mark(&RowRef("n1".to_owned())),
        NoticeMark::Marking
    );
    rt.update(|s, _| {
        s.back();
    });
    settle(&mut rt);
    assert_eq!(rt.state.routes.top(), &Screen::Inbox);
    assert!(rt.state.notifications.opening.is_none());
}

#[test]
fn a_read_notice_opens_without_a_mark() {
    let mut rt = run(inbox(), COMPACT, false);
    tap(&mut rt, "notice-n2");
    assert_eq!(rt.state.sent.len(), 0);
    assert_eq!(rt.state.routes.top(), &Screen::Notice("n2".to_owned()));
}

#[test]
fn an_empty_inbox_says_so_and_a_loading_one_keeps_its_rows() {
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    let loading = run(state, COMPACT, false);
    assert_eq!(
        find(&loading, "inbox-loading").label.as_deref(),
        Some("Loading notifications")
    );
    let (mut state, _) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    with_inbox(&mut state, Vec::new());
    let rt = run(state, COMPACT, false);
    assert!(has(&rt, "inbox-empty"));
    assert!(words(&rt).contains("You are all caught up"));
}

#[test]
fn a_refused_mark_puts_the_row_back_with_a_retry() {
    let mut rt = run(inbox(), COMPACT, false);
    tap(&mut rt, MARK_ALL_READ_KEY);
    rt.update(|s, _| {
        answer(
            s,
            NotificationsAnswer::Refused {
                asked: NotificationsAsked::Mark(MarkScope::All),
                problem: NoticesProblem::Unreachable,
            },
        );
    });
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "inbox-action-failed"));
    assert_eq!(rt.state.unread_notices(), 1, "unread again");
    let retry = rt
        .elements()
        .into_iter()
        .find(|e| e.label.as_deref() == Some("Try again"))
        .and_then(|e| e.key)
        .expect("a retry action");
    tap(&mut rt, &retry);
    assert_eq!(
        rt.state.sent,
        vec![Intent::MarkAllRead, Intent::MarkAllRead]
    );
}

#[test]
fn older_notices_are_asked_for_from_the_foot() {
    let mut state = inbox();
    if let Some(feed) = state.notifications.feed.as_mut() {
        feed.more = true;
    }
    let mut rt = run(state, COMPACT, false);
    assert_touch(&rt);
    tap(&mut rt, "inbox-more");
    assert_eq!(rt.state.sent, vec![Intent::MoreInbox]);
}

#[test]
fn the_inbox_asks_for_notifications_and_shows_where_they_stand() {
    let (mut state, platform) = signed_in(COMPACT);
    state.routes.reset(Screen::Inbox);
    with_inbox(&mut state, Vec::new());
    let mut rt = run(state, COMPACT, false);
    assert!(!has(&rt, "push-ask"), "no line before the device says");
    rt.update(|s, _| s.push_permission(PushPermission::NotAsked));
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "push-ask"));
    assert_touch(&rt);
    tap(&mut rt, "push-allow");
    assert!(
        platform
            .effects()
            .contains(&Effect::PushPermissionRequested)
    );
    rt.update(|s, _| s.push_permission(PushPermission::Denied));
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "push-denied"));
    tap(&mut rt, "action");
    assert!(
        platform
            .effects()
            .contains(&Effect::NotificationSettingsOpened)
    );
    rt.update(|s, _| s.push_permission(PushPermission::Granted));
    rt.frame(1.0 / 60.0);
    assert!(platform.effects().contains(&Effect::PushTokenRequested));
    assert!(!has(&rt, "push-ask") && !has(&rt, "push-denied"));
    rt.update(|s, _| {
        s.notifications.push = Some(PushStanding::Failed {
            problem: NoticesProblem::Unreachable,
            can_register: true,
        });
    });
    rt.frame(1.0 / 60.0);
    assert!(has(&rt, "push-failed"));
    let asked = platform.effects().len();
    tap(&mut rt, "action");
    assert_eq!(
        platform.effects().len(),
        asked + 1,
        "Try again asks the device for its token"
    );
    assert!(has(&rt, "push-registering"));
}
