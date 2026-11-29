// The title bar's tree: regions, labels and states, in every brand and scheme.

use systemprompt_harness::client::screen::governance::{Fix, SyncLine};
use systemprompt_ui_views::frame::{FrameIntent, SizeClass};

use crate::common::{
    DESKTOP, FAILED, Host, LONG, PHONE, Run, assert_focus_in_visual_order, assert_labelled,
    assert_still, find, has, height, matrix, run, titlebar_view, width,
};

#[test]
fn default_names_the_project_instance_and_sync() {
    for (brand, dark) in matrix() {
        let rt = run(Host::new(brand, dark), titlebar_view, DESKTOP);
        assert_still(&rt);
        assert_labelled(&rt);
        assert_focus_in_visual_order(&rt);
        assert_eq!(find(&rt, "titlebar").role, "banner");
        assert_eq!(
            find(&rt, "project-switcher").label.as_deref(),
            Some("enterprise-demo")
        );
        assert_eq!(find(&rt, "toggle-sidebar").expanded, Some(true));
        assert_eq!(find(&rt, "sync").label.as_deref(), Some("Synced 5 min ago"));
        assert!(has(&rt, "instance-name"));
        assert!(!has(&rt, "sync-fix"));
    }
}

#[test]
fn no_project_offers_to_open_one() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.project = None;
    let rt = run(host, titlebar_view, DESKTOP);
    let switcher = find(&rt, "project-switcher");
    assert_eq!(switcher.label.as_deref(), Some("No project"));
    assert_eq!(switcher.description.as_deref(), Some("Open a folder"));
    assert!(!has(&rt, "project-directory"));
}

#[test]
fn signed_out_shows_no_instance() {
    let mut host = Host::new(crate::common::BRAND, true);
    host.signed_in = false;
    let rt = run(host, titlebar_view, DESKTOP);
    assert!(has(&rt, "signed-out"));
    assert!(!has(&rt, "sync"));
}

#[test]
fn sync_failure_names_its_cause_and_a_retry() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.sync = FAILED;
        let mut rt = run(host, titlebar_view, DESKTOP);
        let sync = find(&rt, "sync");
        assert!(
            sync.label
                .as_deref()
                .is_some_and(|l| l.contains("unreachable")),
            "{:?}",
            sync.label
        );
        assert_eq!(find(&rt, "sync-fix").label.as_deref(), Some("Retry"));
        Run::tap(&mut rt, "sync-fix");
        rt.frame(0.0);
        rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::FixSync(Fix::SyncNow)]));
    }
}

#[test]
fn syncing_pulses_and_is_busy() {
    let mut host = Host::new(crate::common::BRAND, false);
    host.sync = SyncLine::Syncing;
    let rt = run(host, titlebar_view, DESKTOP);
    assert!(find(&rt, "sync-dot").loop_phase.is_some());
}

#[test]
fn long_directory_truncates_in_the_middle() {
    let mut host = Host::new(crate::common::BRAND, false);
    if let Some(project) = host.project.as_mut() {
        project.directory = std::path::PathBuf::from(format!(
            "/home/someone/{}/{}",
            LONG.replace(' ', "-"),
            LONG.replace(' ', "/")
        ));
    }
    let rt = run(host, titlebar_view, DESKTOP);
    let dir = find(&rt, "project-directory");
    assert!(
        dir.truncate && dir.text_cut,
        "the directory should be cut: {dir:?}"
    );
    assert!(width(&find(&rt, "titlebar")) <= DESKTOP.0);
}

#[test]
fn compact_meets_the_hit_target() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.size = SizeClass::Compact;
        host.sync = FAILED;
        let target = host.tokens().layout.min_hit_target;
        let rt = run(host, titlebar_view, PHONE);
        for key in ["toggle-sidebar", "project-switcher", "sync-fix"] {
            let e = find(&rt, key);
            assert!(
                width(&e) >= target && height(&e) >= target,
                "{key} is {:?}",
                e.rect
            );
        }
        assert!(!has(&rt, "project-directory"));
        assert_focus_in_visual_order(&rt);
    }
}

#[test]
fn toggle_sends_its_intent() {
    let mut rt = run(
        Host::new(crate::common::BRAND, false),
        titlebar_view,
        DESKTOP,
    );
    Run::tap(&mut rt, "toggle-sidebar");
    rt.frame(0.0);
    assert_eq!(find(&rt, "toggle-sidebar").expanded, Some(false));
}
