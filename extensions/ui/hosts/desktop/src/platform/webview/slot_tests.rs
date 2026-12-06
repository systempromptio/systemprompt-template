//! The live slot over the recording driver: created on the first document,
//! moved only when its rectangle moves, loaded under the frame policy and
//! closed with the page.

use super::driver::{DriverFault, PaneFault, PaneHost};
use super::fake::{DriverCall, RecordingDriver};
use super::policy::Scripts;
use super::slot::{LiveSlot, SlotView, bounds_of};

const RECT: [f32; 4] = [10.0, 20.0, 300.0, 200.0];

fn host() -> PaneHost<RecordingDriver> {
    PaneHost::new(RecordingDriver::default())
}

fn kinds(host: &PaneHost<RecordingDriver>) -> Vec<&'static str> {
    host.driver()
        .calls
        .iter()
        .map(|c| match c {
            DriverCall::Create { .. } => "create",
            DriverCall::Move { .. } => "move",
            DriverCall::Navigate { .. } => "navigate",
            DriverCall::Post { .. } => "post",
            DriverCall::Run { .. } => "run",
            DriverCall::Close { .. } => "close",
        })
        .collect()
}

#[test]
fn without_the_feature_the_slot_is_unavailable_and_sends_nothing() {
    let mut host = host();
    let mut slot = LiveSlot::new(false);
    slot.layout(&mut host, RECT);
    slot.open(&mut host, ("a", "<p>hi</p>", Scripts::Blocked));
    slot.close(&mut host);
    assert_eq!(slot.view(), SlotView::Unavailable);
    assert_eq!(host.driver().calls, Vec::new());
}

#[test]
fn the_pane_is_made_loaded_and_follows_the_slot() {
    let mut host = host();
    let mut slot = LiveSlot::new(true);
    assert_eq!(slot.view(), SlotView::Pending);
    slot.layout(&mut host, RECT);
    assert_eq!(host.driver().calls, Vec::new(), "no pane before a document");
    slot.open(&mut host, ("a", "<p>hi</p>", Scripts::Blocked));
    assert_eq!(slot.view(), SlotView::Shown(1));
    slot.open(&mut host, ("a", "<p>hi</p>", Scripts::Blocked));
    slot.layout(&mut host, [10.2, 20.1, 300.0, 200.0]);
    slot.layout(&mut host, [10.0, 40.0, 300.0, 180.0]);
    assert_eq!(kinds(&host), vec!["create", "navigate", "move", "move"]);
    let last = host.driver().calls.last().cloned();
    assert_eq!(
        last,
        Some(DriverCall::Move {
            pane: 1,
            bounds: bounds_of([10.0, 40.0, 300.0, 180.0])
        })
    );
    let navigated = host.driver().calls.iter().find_map(|c| match c {
        DriverCall::Navigate { html, .. } => Some(html.clone()),
        _ => None,
    });
    assert!(navigated.is_some_and(|h| h.contains("script-src 'none'") && h.ends_with("<p>hi</p>")));
}

#[test]
fn a_new_document_closes_the_old_pane_and_opens_the_next() {
    let mut host = host();
    let mut slot = LiveSlot::new(true);
    slot.open(&mut host, ("a", "<p>a</p>", Scripts::Allowed));
    slot.open(&mut host, ("b", "<p>b</p>", Scripts::Blocked));
    assert_eq!(slot.view(), SlotView::Shown(2));
    slot.close(&mut host);
    slot.close(&mut host);
    assert_eq!(slot.view(), SlotView::Pending);
    assert_eq!(
        kinds(&host),
        vec!["create", "navigate", "close", "create", "navigate", "close"]
    );
}

#[test]
fn a_page_too_large_or_a_failing_backend_is_a_failed_slot() {
    let mut host = host();
    let mut slot = LiveSlot::new(true);
    slot.open(&mut host, ("a", "", Scripts::Blocked));
    assert_eq!(slot.view(), SlotView::Failed);
    assert!(matches!(slot.fault(), Some(PaneFault::Refused(_))));
    let mut broken = PaneHost::new(RecordingDriver {
        failing: true,
        ..RecordingDriver::default()
    });
    let mut other = LiveSlot::new(true);
    other.open(&mut broken, ("a", "<p>a</p>", Scripts::Blocked));
    assert_eq!(other.fault(), Some(PaneFault::Driver(DriverFault::Backend)));
}
