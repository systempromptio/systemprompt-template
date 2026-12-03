//! The pane host over the recording driver.

use super::driver::{
    DriverFault, PaneEvent, PaneFault, PaneHost, document_html, navigation_allowed,
};
use super::fake::{DriverCall, RecordingDriver};
use super::pane::{Bounds, Frame, Refused, Request, Seen};
use super::policy::{FRAME_NAME, Scripts};
use super::report::Report;

const PLACE: Bounds = Bounds {
    x: 1.0,
    y: 2.0,
    width: 3.0,
    height: 4.0,
};

fn load(html: &str) -> Request {
    Request::Load {
        html: html.to_owned(),
        scripts: Scripts::Blocked,
    }
}

#[test]
fn the_first_placement_creates_the_view_and_the_next_moves_it() {
    let mut host = PaneHost::new(RecordingDriver::default());
    assert_eq!(host.request(7, &Request::SetBounds(PLACE)), Ok(()));
    assert_eq!(host.request(7, &Request::SetBounds(PLACE)), Ok(()));
    assert_eq!(
        host.driver().calls,
        vec![
            DriverCall::Create {
                pane: 7,
                name: format!("{FRAME_NAME}:7"),
                bounds: PLACE
            },
            DriverCall::Move {
                pane: 7,
                bounds: PLACE
            },
        ]
    );
}

#[test]
fn a_load_navigates_to_the_document_under_its_policy() {
    let mut host = PaneHost::new(RecordingDriver::default());
    assert_eq!(host.request(1, &load("<p>a</p>")), Ok(()));
    assert_eq!(host.request(1, &load("<p>b</p>")), Ok(()));
    let navigations: Vec<(u64, String)> = host
        .driver()
        .calls
        .iter()
        .filter_map(|call| match call {
            DriverCall::Navigate { document, html, .. } => Some((*document, html.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(navigations.len(), 2);
    assert_eq!(navigations[1].0, 2);
    assert_eq!(
        navigations[1].1,
        document_html("<p>b</p>", Scripts::Blocked)
    );
    assert!(navigations[1].1.contains("script-src 'none'"));
}

#[test]
fn only_the_current_document_reports_and_a_closed_pane_refuses() {
    let press = || r#"{"kind":"press"}"#.to_owned();
    let mut host = PaneHost::new(RecordingDriver {
        queued: vec![
            PaneEvent::Loaded {
                pane: 1,
                document: 1,
            },
            PaneEvent::Loaded {
                pane: 1,
                document: 2,
            },
            PaneEvent::Message {
                pane: 1,
                document: 2,
                payload: press(),
            },
            PaneEvent::Message {
                pane: 9,
                document: 1,
                payload: press(),
            },
        ],
        ..RecordingDriver::default()
    });
    assert_eq!(host.request(1, &load("<p>a</p>")), Ok(()));
    assert_eq!(host.request(1, &load("<p>b</p>")), Ok(()));
    let current = Frame {
        pane: 1,
        document: 2,
    };
    assert_eq!(
        host.poll(),
        vec![
            Seen::Ready(current),
            Seen::Report(current, Report::Press {})
        ]
    );
    assert_eq!(host.request(1, &Request::Dispose), Ok(()));
    assert_eq!(
        host.request(1, &Request::Post("x".to_owned())),
        Err(PaneFault::Refused(Refused::Disposed))
    );
    assert_eq!(
        host.driver().calls.last(),
        Some(&DriverCall::Close { pane: 1 })
    );
    assert_eq!(host.held(), 0, "a disposed pane leaves nothing behind");
    assert_eq!(host.request(2, &load("<p>c</p>")), Ok(()));
    assert_eq!(host.held(), 1);
}

#[test]
fn the_policy_follows_a_leading_doctype_so_the_page_stays_in_standards_mode() {
    let page = document_html("\n<!DOCTYPE html><p>a</p>", Scripts::Blocked);
    assert!(page.starts_with("\n<!DOCTYPE html><meta http-equiv="));
    assert!(page.ends_with("><p>a</p>"));
    let bare = document_html("<p>a</p>", Scripts::Blocked);
    assert!(bare.starts_with("<meta http-equiv="));
}

#[test]
fn a_failing_backend_is_reported_as_such() {
    let mut host = PaneHost::new(RecordingDriver {
        failing: true,
        ..RecordingDriver::default()
    });
    assert_eq!(
        host.request(1, &Request::SetBounds(PLACE)),
        Err(PaneFault::Driver(DriverFault::Backend))
    );
}

#[test]
fn navigation_goes_through_the_frame_policy() {
    let name = format!("{FRAME_NAME}:1");
    assert!(navigation_allowed(&name, "about:blank"));
    assert!(navigation_allowed(&name, "about:blank#heading"));
    assert!(!navigation_allowed(&name, "https://evil.example/"));
    assert!(!navigation_allowed(&name, "https://evil.example/#x"));
}
