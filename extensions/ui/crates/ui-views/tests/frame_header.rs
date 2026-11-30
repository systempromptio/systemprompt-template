// The session header's tree in each state, and that the loading placeholder
// takes the size the header keeps once ready.

use systemprompt_harness::client::screen::session_header::{HeaderState, RunPhase};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{
    BRAND, DESKTOP, Host, LONG, PHONE, Run, assert_labelled, assert_still, at, find, has,
    header_view, height, matrix, run,
};

fn title_key(host: &Host) -> String {
    format!("header-title-{}", host.ids[0].as_str())
}

#[test]
fn ready_shows_title_run_and_changes() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.selected = Some(0);
        host.header = Some(host.ready(0));
        let key = title_key(&host);
        let rt = run(host, header_view, DESKTOP);
        assert_still(&rt);
        assert_labelled(&rt);
        let title = find(&rt, &key);
        assert_eq!(title.role, "heading");
        assert_eq!(title.level, Some(1));
        assert_eq!(
            find(&rt, "changes").label.as_deref(),
            Some("Changes: 2 files, +12 -3")
        );
    }
}

#[test]
fn flags_and_retry_are_badges() {
    let mut host = Host::new(BRAND, true);
    host.selected = Some(0);
    let mut state = host.ready(0);
    if let HeaderState::Ready(header) = &mut state {
        header.run = RunPhase::Retry {
            attempt: 2,
            next_ms: 4_000,
        };
        header.failed = true;
        header.reverted = true;
        header.child = true;
    }
    host.header = Some(state);
    let rt = run(host, header_view, DESKTOP);
    let labels: Vec<String> = rt.elements().into_iter().filter_map(|e| e.label).collect();
    for want in [
        "Retrying, attempt 2",
        "Last run failed",
        "Reverted",
        "Subagent",
    ] {
        assert!(labels.iter().any(|l| l == want), "no {want} in {labels:?}");
    }
}

#[test]
fn loading_keeps_the_ready_layout() {
    for (brand, dark) in matrix() {
        for size in [SizeClass::Regular, SizeClass::Compact] {
            let mut host = Host::new(brand, dark);
            host.size = size;
            let loading = run(host, header_view, DESKTOP);
            assert_eq!(find(&loading, "header-loading").role, "status");
            let mut host = Host::new(brand, dark);
            host.size = size;
            host.selected = Some(0);
            host.header = Some(host.ready(0));
            let ready = run(host, header_view, DESKTOP);
            let (a, b) = (
                find(&loading, "session-header"),
                find(&ready, "session-header"),
            );
            assert!(
                (height(&a) - height(&b)).abs() < 0.5,
                "loading {} ready {}",
                height(&a),
                height(&b)
            );
            // The title's box: the reveal moves its origin and height by nothing.
            let (a, b) = (
                at(&loading, "header-loading/title-slot"),
                at(&ready, "header-ready/title-slot"),
            );
            for i in [0, 1, 3] {
                assert!(
                    (a.rect[i] - b.rect[i]).abs() < 0.01,
                    "title box {i}: {:?} {:?}",
                    a.rect,
                    b.rect
                );
            }
        }
    }
}

#[test]
fn missing_offers_a_new_session() {
    let mut host = Host::new(BRAND, false);
    host.header = Some(HeaderState::Missing);
    let mut rt = run(host, header_view, DESKTOP);
    assert!(has(&rt, "header-missing"));
    assert_eq!(
        find(&rt, "missing-title").text.as_deref(),
        Some("Session not found")
    );
    assert!(
        find(&rt, "missing-body")
            .text
            .as_deref()
            .is_some_and(|b| b.contains("Start a new session"))
    );
    Run::tap(&mut rt, "missing-new-session");
    rt.frame(0.0);
    rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::NewSession]));
}

#[test]
fn long_title_truncates_and_compact_keeps_one_line() {
    let mut host = Host::new(BRAND, false);
    host.titles[0] = Some(LONG.to_owned());
    host.size = SizeClass::Compact;
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    let key = title_key(&host);
    let rt = run(host, header_view, PHONE);
    let title = find(&rt, &key);
    assert!(
        title.text_cut,
        "a long title should be cut: {:?} in {:?}",
        title.rect,
        find(&rt, "session-header").rect
    );
    let marks = find(&rt, "marks").rect;
    let (a, b) = (
        title.rect[1] + title.rect[3] / 2.0,
        marks[1] + marks[3] / 2.0,
    );
    assert!(
        (a - b).abs() < 1.0,
        "compact keeps the marks beside the title"
    );
}
