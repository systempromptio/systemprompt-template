// The inbox in each state at every size, brand and scheme: day groups,
// unread markers and the unread count as a label, the empty inbox as one
// muted line, loading
// at the rows' height, failed, offline and refused; toasts in a polite live
// region; and the inbox by keyboard.

use systemprompt_screens::config::{Action, Rule};
use systemprompt_screens::governance::Ago;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::governance::{PageLoad, PolicyRefusal, PolicySource, two_line_height};
use systemprompt_ui_views::notifications::{
    INBOX_KEY, Notice, NotificationIntent, Subject, notice_toast_in,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::notifications_host::{InboxApp, model, view};
use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, focused, has, matrix, press, read, run,
    sizes, tokens,
};

fn loads() -> Vec<PageLoad> {
    vec![
        PageLoad::Loading,
        PageLoad::Ready,
        PageLoad::Offline,
        PageLoad::Empty,
        PageLoad::Stale {
            since: Ago::Minutes(5),
            cause: "The instance could not be reached.".to_owned(),
        },
        PageLoad::Failed {
            cause: "The inbox did not answer".to_owned(),
        },
        PageLoad::Refused(PolicyRefusal {
            rule: Rule::new("inbox", "*", Action::Deny),
            source: PolicySource::Organisation,
            scope: "notifications on this device".to_owned(),
        }),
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
                    PageLoad::Loading => assert_eq!(find(&rt, "inbox-loading").role, "status"),
                    PageLoad::Ready | PageLoad::Offline => assert!(has(&rt, "notice-n1")),
                    PageLoad::Empty => assert!(has(&rt, "inbox-empty")),
                    PageLoad::Stale { .. } => {
                        assert!(has(&rt, "inbox-stale"));
                        assert!(has(&rt, "notice-n1"));
                    },
                    PageLoad::Failed { .. } => assert!(has(&rt, "inbox-retry")),
                    PageLoad::Refused(_) => assert!(has(&rt, "inbox-ask")),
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
fn offline_shows_the_last_notices_with_no_banner_of_its_own() {
    for (size, window) in sizes() {
        let mut app = InboxApp::new(BRAND, false, size);
        app.model = model(PageLoad::Offline);
        let rt = run(app, view, window, false);
        assert!(!has(&rt, "inbox-offline"), "the frame's strip says offline");
        assert!(has(&rt, "notice-n1"));
    }
}

#[test]
fn an_empty_inbox_is_one_muted_line() {
    for (size, window) in sizes() {
        let mut app = InboxApp::new(BRAND, false, size);
        app.model.notices.clear();
        app.model.unread = 0;
        app.model.more = false;
        let rt = run(app, view, window, false);
        assert!(has(&rt, "inbox-empty") && !has(&rt, "inbox-check"));
        assert!(!has(&rt, "mark-all"));
    }
}

#[test]
fn loading_rows_stand_where_the_notices_land() {
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            let t = tokens(brand, dark);
            let mut app = InboxApp::new(brand, dark, size);
            app.model = model(PageLoad::Loading);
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
fn a_posted_message_points_at_its_thread_in_place_of_repeating_it() {
    let mut app = InboxApp::new(BRAND, false, SizeClass::Regular);
    let about = |subject| Notice {
        body: "the words of the message".to_owned(),
        subject,
        ..app.model.notices[0].clone()
    };
    let posted = Notice {
        id: RowRef("n9".to_owned()),
        ..about(Subject::Conversation(RowRef("k1".to_owned())))
    };
    let plain = Notice {
        id: RowRef("n8".to_owned()),
        ..about(Subject::Feed)
    };
    for (locale, line) in [
        (Locale::En, "New message, open it in Messages"),
        (Locale::Es, "Mensaje nuevo, ábrelo en Mensajes"),
        (Locale::Fr, "Nouveau message, ouvrez-le dans Messages"),
        (Locale::Nl, "Nieuw bericht, open het in Berichten"),
    ] {
        app.model.locale = locale;
        app.model.notices = vec![posted.clone(), plain.clone()];
        let rt = run(app_clone(&app), view, REGULAR, false);
        let described = find(&rt, "notice-n9").description.unwrap_or_default();
        assert!(described.starts_with(line), "{locale:?}: {described}");
        assert!(!described.contains("the words"));
        let kept = find(&rt, "notice-n8").description.unwrap_or_default();
        assert!(kept.contains("the words of the message"));
        let toast = notice_toast_in(&posted, locale);
        assert!(format!("{toast:?}").contains(line));
    }
}

fn app_clone(app: &InboxApp) -> InboxApp {
    let mut next = InboxApp::new(app.brand, app.dark, app.size);
    next.model = app.model.clone();
    next
}
