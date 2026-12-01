// The title bar's status control with the update beside the sync, in every
// phase: the green dot while synced and quiet (a check changes nothing), a
// determinate bar while it downloads with the percent in its name, the
// Update pill once ready and busy while it installs, the warning dot on a
// failed step, a sync failure always winning; the control shows whether the
// sidebar is open or not. The flyout it opens holds the sync and the
// update sections with each phase's controls under their keys.

use systemprompt_screens::governance::{Ago, SyncFailure, SyncLine};
use systemprompt_ui_views::components::feedback::Tone;
use systemprompt_ui_views::components::theme::rune::{Cx, El, ElementInfo, Env, Runtime, col};
use systemprompt_ui_views::frame::work::ColumnDrag;
use systemprompt_ui_views::frame::{
    BarExtras, FrameIntent, StatusMark, UpdateBar, UpdateLine, UpdateView, titlebar_updating,
};

use crate::common::{BRAND, DESKTOP, Host, Run, matrix, status};

struct Bar {
    host: Host,
    view: UpdateView,
    flyout: bool,
    intents: Vec<FrameIntent>,
}

fn send(bar: &mut Bar, intent: FrameIntent) {
    if intent == FrameIntent::ShowStatus {
        bar.flyout = !bar.flyout;
    }
    bar.intents.push(intent);
}

fn close(bar: &mut Bar) {
    bar.flyout = false;
}

fn view(bar: &Bar, _: &mut Cx<Bar>) -> El {
    let t = bar.host.tokens();
    let mut layer = Vec::new();
    let update = UpdateBar {
        view: &bar.view,
        open: bar.flyout,
        close,
        reduced_motion: true,
    };
    let extras = BarExtras {
        menu: None,
        update: Some(&update),
        centre: None,
        pane: None,
        drag: ColumnDrag::default(),
        caption_trailing: 0.0,
        fit: None,
        layer: &mut layer,
    };
    let top = titlebar_updating(
        t,
        &bar.host.titlebar_model(),
        &status(&bar.host),
        None,
        extras,
        bar.host.size,
        send,
    );
    col()
        .key("root")
        .w_full()
        .h_full()
        .child(top)
        .children(layer)
}

fn line(line: UpdateLine) -> UpdateView {
    UpdateView {
        current: "0.87.0".to_owned(),
        channel: "internal".to_owned(),
        line,
        error: None,
        notes: true,
        snoozed: false,
    }
}

fn shown(sidebar: bool, view: UpdateView, flyout: bool) -> Runtime<Bar> {
    let mut host = Host::new(BRAND, false);
    host.open = sidebar;
    let bar = Bar {
        host,
        view,
        flyout,
        intents: Vec::new(),
    };
    let mut rt = Runtime::new(bar, view_fn(), DESKTOP, Env::new(false, 2.0));
    rt.frame(0.0);
    rt
}

const fn view_fn() -> fn(&Bar, &mut Cx<Bar>) -> El {
    view
}

fn find(rt: &Runtime<Bar>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key) && !e.exiting)
        .unwrap_or_else(|| panic!("no element keyed {key}"))
}

fn has(rt: &Runtime<Bar>, key: &str) -> bool {
    rt.elements()
        .iter()
        .any(|e| e.key.as_deref() == Some(key) && !e.exiting)
}

fn sent(rt: &mut Runtime<Bar>) -> Vec<FrameIntent> {
    let mut out = Vec::new();
    rt.update(|bar, _| out = bar.intents.clone());
    out
}

fn downloading() -> UpdateLine {
    UpdateLine::Downloading {
        version: "0.87.1".to_owned(),
        received: 512 * 1024,
        total: 2 * 1024 * 1024,
    }
}

fn ready() -> UpdateLine {
    UpdateLine::Ready {
        version: "0.87.1".to_owned(),
    }
}

#[test]
fn the_mark_is_the_more_urgent_of_the_sync_and_the_update() {
    let synced = Some(SyncLine::Synced {
        ago: Ago::Minutes(5),
    });
    let failed = Some(SyncLine::Failed {
        kind: SyncFailure::Unreachable,
        ago: Ago::Minutes(1),
    });
    let quiet = [UpdateLine::Idle, UpdateLine::Checking, UpdateLine::UpToDate];
    for quiet in quiet {
        assert_eq!(
            StatusMark::of(synced, &line(quiet)),
            StatusMark::Dot(Tone::Success)
        );
    }
    assert_eq!(
        StatusMark::of(synced, &line(downloading())),
        StatusMark::Progress {
            fraction: 0.25,
            percent: 25
        }
    );
    assert_eq!(
        StatusMark::of(synced, &line(ready())),
        StatusMark::Pill { busy: false }
    );
    let installing = UpdateLine::Installing {
        version: "0.87.1".to_owned(),
    };
    assert_eq!(
        StatusMark::of(synced, &line(installing)),
        StatusMark::Pill { busy: true }
    );
    let broken = UpdateLine::Failed("offline".to_owned());
    assert_eq!(
        StatusMark::of(synced, &line(broken)),
        StatusMark::Dot(Tone::Warning)
    );
    assert_eq!(
        StatusMark::of(failed, &line(ready())),
        StatusMark::Dot(Tone::Danger)
    );
    let snoozed = UpdateView {
        snoozed: true,
        ..line(ready())
    };
    assert_eq!(
        StatusMark::of(synced, &snoozed),
        StatusMark::Dot(Tone::Success)
    );
}

#[test]
fn with_the_sidebar_hidden_the_control_carries_each_phase() {
    for (brand, dark) in matrix() {
        let mut host = Host::new(brand, dark);
        host.open = false;
        let bar = Bar {
            host,
            view: line(UpdateLine::Checking),
            flyout: false,
            intents: Vec::new(),
        };
        let mut rt = Runtime::new(bar, view_fn(), DESKTOP, Env::new(dark, 2.0));
        rt.frame(0.0);
        assert_eq!(find(&rt, "sync").label.as_deref(), Some("Synced 5 min ago"));
        assert!(has(&rt, "sync-dot"), "a check leaves the dot as it is");
    }
    let rt = shown(false, line(downloading()), false);
    assert_eq!(
        find(&rt, "sync").label.as_deref(),
        Some("Downloading 0.87.1: 25%")
    );
    assert!(has(&rt, "update-progress"));
    let mut rt = shown(false, line(ready()), false);
    assert!(has(&rt, "update-pill") && !has(&rt, "sync"));
    Run::tap(&mut rt, "update-pill");
    rt.frame(0.0);
    assert_eq!(sent(&mut rt), [FrameIntent::ShowStatus]);
    let installing = UpdateLine::Installing {
        version: "0.87.1".to_owned(),
    };
    let mut rt = shown(false, line(installing), false);
    Run::tap(&mut rt, "update-pill");
    rt.frame(0.0);
    assert!(sent(&mut rt).is_empty(), "the busy pill takes no press");
    let rt = shown(false, line(UpdateLine::Failed("offline".to_owned())), false);
    assert_eq!(find(&rt, "sync").label.as_deref(), Some("offline"));
}

#[test]
fn with_the_sidebar_open_the_bar_still_carries_the_control() {
    let rt = shown(true, line(UpdateLine::UpToDate), false);
    assert_eq!(find(&rt, "sync").label.as_deref(), Some("Synced 5 min ago"));
    assert!(
        !has(&rt, "status-anchor"),
        "the dot itself anchors the flyout"
    );
    let rt = shown(true, line(ready()), false);
    assert!(has(&rt, "update-pill") && !has(&rt, "sync"));
    let rt = shown(true, line(downloading()), false);
    assert_eq!(
        find(&rt, "sync").label.as_deref(),
        Some("Downloading 0.87.1: 25%")
    );
}

#[test]
fn pressing_the_pill_opens_the_flyout_with_both_sections() {
    let mut rt = shown(true, line(ready()), false);
    assert!(!has(&rt, "status-update"));
    Run::tap(&mut rt, "update-pill");
    rt.frame(0.0);
    assert!(has(&rt, "status-sync") && has(&rt, "status-update"));
    assert_eq!(
        find(&rt, "status-sync-line").text.as_deref(),
        Some("Synced 5 min ago")
    );
    for key in ["update-restart", "update-later", "update-notes"] {
        assert!(has(&rt, key), "a ready update offers {key}");
    }
    Run::tap(&mut rt, "update-restart");
    rt.frame(0.0);
    assert!(
        sent(&mut rt).contains(&FrameIntent::UpdateRestart),
        "Restart to update sends its intent"
    );
}

#[test]
fn the_flyout_offers_each_phase_its_controls() {
    let cases = [
        (
            UpdateLine::UpToDate,
            "update-check",
            FrameIntent::CheckForUpdates,
        ),
        (
            UpdateLine::Available {
                version: "0.87.1".to_owned(),
            },
            "update-download",
            FrameIntent::UpdateDownload,
        ),
        (downloading(), "update-cancel", FrameIntent::UpdateCancel),
        (ready(), "update-later", FrameIntent::UpdateLater),
        (
            UpdateLine::Failed("offline".to_owned()),
            "update-check",
            FrameIntent::CheckForUpdates,
        ),
    ];
    for (phase, key, intent) in cases {
        let mut rt = shown(true, line(phase.clone()), true);
        assert!(has(&rt, key), "{phase:?} offers {key}");
        Run::tap(&mut rt, key);
        rt.frame(0.0);
        assert_eq!(sent(&mut rt).last(), Some(&intent), "{phase:?}");
    }
    let rt = shown(true, line(downloading()), true);
    assert!(has(&rt, "update-progress-bar"));
    let rt = shown(
        true,
        line(UpdateLine::Disabled("a development build".to_owned())),
        true,
    );
    assert_eq!(
        find(&rt, "update-line").text.as_deref(),
        Some("a development build")
    );
    assert!(
        !has(&rt, "update-check"),
        "a disabled build offers no check"
    );
}
