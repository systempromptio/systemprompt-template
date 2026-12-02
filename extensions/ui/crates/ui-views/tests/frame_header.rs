// The session header's tree in each state: the header rides in the toolbar
// row, so every state is one line of the same height.

use systemprompt_screens::session_header::{HeaderState, RunPhase};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{
    BRAND, DESKTOP, Host, LONG, PHONE, Run, assert_labelled, assert_still, find, frame_view, has,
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
fn retry_and_failure_are_marked_and_nothing_else() {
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
    for want in ["Retrying, attempt 2", "Last run failed"] {
        assert!(labels.iter().any(|l| l == want), "no {want} in {labels:?}");
    }
    for gone in ["Reverted", "Subagent"] {
        assert!(!labels.iter().any(|l| l == gone), "{gone} in the toolbar");
    }
}

#[test]
fn loading_keeps_the_ready_height() {
    for (brand, dark) in matrix() {
        for size in [SizeClass::Regular, SizeClass::Compact] {
            let mut host = Host::new(brand, dark);
            host.size = size;
            let loading = run(host, header_view, DESKTOP);
            assert_eq!(find(&loading, "session-header").role, "status");
            assert!(has(&loading, "header-note"));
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
        }
    }
}

#[test]
fn missing_is_one_line_and_a_new_session() {
    let mut host = Host::new(BRAND, false);
    host.header = Some(HeaderState::Missing);
    let mut rt = run(host, header_view, DESKTOP);
    assert_eq!(
        find(&rt, "header-note").text.as_deref(),
        Some("Session not found")
    );
    assert!(!has(&rt, "missing-body"));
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
    assert!(
        !has(&rt, "changes"),
        "at Compact the pane toggle opens the changes"
    );
}

// In a narrow window the header's pills narrow and are cut inside their own
// boxes rather than running under the toolbar's trailing icons (N8).
#[test]
fn the_header_yields_before_the_trailing_icons() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    let mut header = host.ready(0);
    if let HeaderState::Ready(h) = &mut header {
        h.title = Some(LONG.to_owned());
        h.run = RunPhase::Retry {
            attempt: 2,
            next_ms: 4_000,
        };
        h.failed = true;
    }
    host.header = Some(header);
    let rt = run(host, frame_view, (640.0, 800.0));
    let edge = ["open-palette", "toggle-pane"]
        .map(|k| find(&rt, k).rect[0])
        .into_iter()
        .fold(f32::INFINITY, f32::min);
    for key in ["run-retry", "run-failed", "changes"] {
        let e = find(&rt, key);
        let end = e.rect[0] + e.rect[2];
        assert!(
            end <= edge + 0.5,
            "{key} ends at {end}, past the icons at {edge}"
        );
    }
}

// The session title reads as a title: body size at the title weight, not
// regular body text (NF-32).
#[test]
fn the_title_has_a_title_weight_at_body_size() {
    use systemprompt_ui_components::typography::TextRole;
    let mut host = Host::new(BRAND, false);
    host.selected = Some(0);
    host.header = Some(host.ready(0));
    let key = title_key(&host);
    let t = host.tokens();
    let (body, strong) = (
        TextRole::Body.style(t, SizeClass::Regular),
        TextRole::BodyStrong.style(t, SizeClass::Regular),
    );
    let rt = run(host, header_view, DESKTOP);
    let style = find(&rt, &key)
        .text_style
        .unwrap_or_else(|| panic!("the title has no text style"));
    assert!(
        (style.size - body.size).abs() < 0.01,
        "body size, not {}",
        style.size
    );
    assert!(
        (style.weight - strong.weight).abs() < 0.5 && style.weight > body.weight,
        "a title weight, not {}",
        style.weight
    );
}

// Where the signature moments run, the title's shimmer is the one running
// indicator: the header draws no run dot beside the title, and no strip
// under it.
#[test]
#[expect(clippy::needless_collect, reason = "the collected list is read twice")]
fn a_busy_run_draws_no_dot_beside_the_title() {
    systemprompt_ui_components::environment::set(
        systemprompt_ui_components::environment::Environment {
            material: false,
            translucent: true,
            effects: true,
        },
    );
    let mut host = Host::new(BRAND, false);
    host.selected = Some(1);
    host.header = Some(host.ready(1));
    let mut rt = run(host, header_view, DESKTOP);
    rt.frame(0.25);
    assert!(!has(&rt, "run"), "a dot beside the title");
    let loops: Vec<_> = rt
        .elements()
        .into_iter()
        .filter(|e| e.loop_phase.is_some() && !e.exiting && e.key.as_deref() != Some("shimmer"))
        .collect();
    assert!(loops.is_empty(), "only the shimmer may loop");
    let header = find(&rt, "session-header");
    assert_eq!(header.fill.a, 0.0, "the header sits on the ground");
    systemprompt_ui_components::environment::set(
        systemprompt_ui_components::environment::Environment::default(),
    );
}

// Where the signature moments are off (the CPU renderer, reduced
// transparency) the run dot is the running indicator in the shimmer's place.
#[test]
fn a_busy_run_pulses_a_dot_where_the_shimmer_cannot_run() {
    let mut host = Host::new(BRAND, false);
    host.selected = Some(1);
    host.header = Some(host.ready(1));
    let mut rt = run(host, header_view, DESKTOP);
    rt.frame(0.25);
    assert!(has(&rt, "run"), "no running indicator without the shimmer");
}
