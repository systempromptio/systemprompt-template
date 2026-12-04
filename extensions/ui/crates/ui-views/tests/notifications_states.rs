// The inbox in each state at every size, brand and scheme: day groups,
// unread markers and the unread count as a label, the empty inbox as the
// kit's designed empty state, loading
// at the rows' height, failed and refused; toasts in a polite live
// region; and the inbox by keyboard.

use systemprompt_ui_views::components::locale::{Elapsed, Locale};
use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::two_line_height;
use systemprompt_ui_views::notifications::{
    FeedLoad, INBOX_KEY, NotificationIntent, notice_toast_in,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::notifications_host::{InboxApp, model, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, focused, has, matrix, press, read, run,
    sizes, tokens,
};

fn loads() -> Vec<FeedLoad> {
    vec![
        FeedLoad::Loading,
        FeedLoad::Ready,
        FeedLoad::Empty,
        FeedLoad::Stale {
            since: Elapsed::Minutes(5),
            cause: "The instance could not be reached.".to_owned(),
        },
        FeedLoad::Failed {
            cause: "The inbox did not answer".to_owned(),
        },
        FeedLoad::Refused {
            reason: "Notifications are not available on this device.".to_owned(),
        },
    ]
}

#[test]
fn every_state_draws_at_every_size_brand_and_scheme() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in loads() {
                let mut app = InboxApp::new(brand, dark, size);
                app.model = model(load.clone());
                let rt = run(app, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert!(has(&rt, INBOX_KEY));
                match load {
                    FeedLoad::Loading => assert_eq!(find(&rt, "inbox-loading").role, "status"),
                    FeedLoad::Ready => assert!(has(&rt, "notice-n1")),
                    FeedLoad::Empty => assert!(has(&rt, "inbox-empty")),
                    FeedLoad::Stale { .. } => {
                        assert!(has(&rt, "inbox-stale"));
                        assert!(has(&rt, "notice-n1"));
                    },
                    FeedLoad::Failed { .. } => assert!(has(&rt, "inbox-retry")),
                    FeedLoad::Refused { .. } => assert!(has(&rt, "inbox-ask")),
                }
            }
        }
    }
}

#[test]
fn notices_group_by_day_with_unread_marked_and_counted() {
    let t = tokens(BRAND, false);
    let rt = run(
        InboxApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    assert_eq!(find(&rt, "inbox-day-Today").role, "list");
    assert!(has(&rt, "inbox-day-Yesterday"));
    assert_eq!(
        find(&rt, "notice-n1").label.as_deref(),
        Some("Unread: Run finished")
    );
    assert_eq!(
        find(&rt, "notice-n3").label.as_deref(),
        Some("Document shared")
    );
    assert_eq!(find(&rt, "notice-n1-unread").fill, t.kit.c.bg_accent);
    let count = find(&rt, "inbox-count");
    assert_eq!(count.label.as_deref(), Some("2 unread"));
    assert_eq!(count.role, "status");
    assert!(has(&rt, "mark-all") && has(&rt, "inbox-more"));
}

#[test]
fn an_empty_inbox_is_the_designed_empty_state() {
    for (size, window) in sizes() {
        let mut app = InboxApp::new(BRAND, false, size);
        app.model.notices.clear();
        app.model.unread = 0;
        app.model.more = false;
        let rt = run(app, view, window, false);
        let empty = find(&rt, "inbox-empty");
        assert_eq!(empty.role, "status");
        assert_eq!(empty.label.as_deref(), Some("You are all caught up."));
        assert!(has(&rt, "inbox-empty-glyph") && has(&rt, "inbox-empty-title"));
        assert!(has(&rt, "inbox-empty-line"));
        assert!(!has(&rt, "mark-all"));
    }
}

#[test]
fn the_page_has_its_title_line_and_region() {
    let rt = run(
        InboxApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let title = find(&rt, "inbox-title");
    assert_eq!(title.role, "heading");
    assert_eq!(title.label.as_deref(), Some("Inbox"));
    assert!(has(&rt, "inbox-description"));
    assert_eq!(find(&rt, "inbox-body").role, "region");
    let actions = find(&rt, "inbox-actions").rect;
    let mark = find(&rt, "mark-all").rect;
    assert!(mark[0] >= actions[0] && mark[0] + mark[2] <= actions[0] + actions[2] + 0.5);
}

#[test]
fn an_unread_row_is_drawn_apart_from_a_read_one() {
    let t = tokens(BRAND, false);
    let rt = run(
        InboxApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    assert_eq!(find(&rt, "notice-n1-unread").fill, t.kit.c.bg_accent);
    assert_ne!(find(&rt, "notice-n3-unread").fill, t.kit.c.bg_accent);
    assert_ne!(
        find(&rt, "notice-n1-body").text_color,
        find(&rt, "notice-n3-body").text_color,
        "a read row's preview is muted"
    );
    let title = find(&rt, "notice-n3-title").rect;
    let heading = find(&rt, "inbox-day-Yesterday-title").rect;
    let more = find(&rt, "inbox-more").rect;
    assert!(
        (title[0] - more[0]).abs() < 0.5,
        "Show older starts at the titles"
    );
    assert!(heading[0] <= title[0] + 0.5);
    assert!(more[2] < title[2], "Show older keeps its own width");
}

#[test]
fn nothing_is_wider_than_a_small_window() {
    const SMALL: (f32, f32) = (1000.0, 700.0);
    for load in loads() {
        let mut app = InboxApp::new(BRAND, false, SizeClass::Regular);
        app.model = model(load);
        let rt = run(app, view, SMALL, false);
        for e in rt.elements().into_iter().filter(|e| !e.exiting) {
            assert!(
                e.rect[0] >= -0.5 && e.rect[0] + e.rect[2] <= SMALL.0 + 0.5,
                "{:?} {:?}",
                e.key,
                e.rect
            );
        }
    }
}

#[test]
fn loading_rows_stand_where_the_notices_land() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let t = tokens(brand, dark);
            let mut app = InboxApp::new(brand, dark, size);
            app.model = model(FeedLoad::Loading);
            let loading = run(app, view, window, dark);
            let ready = run(InboxApp::new(brand, dark, size), view, window, dark);
            assert_eq!(
                find(&loading, "inbox-header").rect,
                find(&ready, "inbox-header").rect
            );
            let padded = two_line_height(t, size);
            let row = find(&loading, "inbox-loading-row-0").rect;
            assert!((row[3] - padded).abs() < 0.5, "{row:?}");
            let notice = find(&ready, "notice-n3").rect;
            assert!(
                (notice[3] - padded).abs() < 0.5,
                "a row is a two-line row, no taller: {notice:?}"
            );
        }
    }
}

#[test]
fn a_toast_arrives_in_a_polite_live_region() {
    let mut app = InboxApp::new(BRAND, false, SizeClass::Regular);
    let notice = app.model.notices[1].clone();
    app.queue.push(notice_toast_in(&notice, Locale::En), 0.0);
    let rt = run(app, view, REGULAR, false);
    let region = find(&rt, "toast-region");
    assert_eq!(region.role, "region");
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.label.as_deref() == Some("Approval needed") && !e.exiting)
    );
}

#[test]
fn the_inbox_by_keyboard_opens_a_notice() {
    let mut rt = run(
        InboxApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    for _ in 0..12 {
        if focused(&rt).as_deref() == Some("notice-n2") {
            break;
        }
        press(&mut rt, Key::Tab);
    }
    assert_eq!(focused(&rt).as_deref(), Some("notice-n2"));
    press(&mut rt, Key::Text(" ".into()));
    rt.frame(0.0);
    assert!(read(&mut rt, |a| a
        .intents
        .contains(&NotificationIntent::Open(RowRef("n2".to_owned())))));
}

#[test]
fn the_hairlines_run_the_whole_row_from_the_dot() {
    let rt = run(
        InboxApp::new(BRAND, false, SizeClass::Regular),
        view,
        REGULAR,
        false,
    );
    let row = find(&rt, "notice-n1").rect;
    let rules: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("inbox-day-") && k.ends_with("-rule-1"))
        })
        .collect();
    assert!(!rules.is_empty(), "a hairline divides the rows");
    for rule in rules {
        assert!(
            rule.rect[0] <= row[0] + 0.5,
            "the hairline starts at the row's leading edge, not the titles'"
        );
    }
    let heading = find(&rt, "inbox-day-Yesterday-title").rect;
    let dot = find(&rt, "notice-n1-unread").rect;
    assert!(
        heading[0] <= dot[0] + 0.5,
        "the day's name stands over the dots, at the list's edge"
    );
    let glyph = find(&rt, "notice-n1-glyph").rect;
    assert!(
        dot[0] + dot[2] <= glyph[0] + glyph[2] + 0.5 && dot[0] >= glyph[0] - 0.5,
        "the unread dot is a badge on the glyph, one leading slot"
    );
}
