//! The observer, the marker and the restorer as scripts: what they report
//! and through what, the blocks they number and the bounds they keep.

use super::driver::{PaneEvent, PaneHost};
use super::fake::{DriverCall, RecordingDriver};
use super::marker::jump;
use super::observer::{BLOCK_ATTRIBUTE, MarkThread, marker, observer, restorer};
use super::pane::{Frame, Request, Seen};
use super::policy::{FARTHEST, Scripts};
use super::report::{Report, is_frame_message};

#[test]
fn the_restorer_scrolls_to_the_place_and_refuses_past_the_farthest() {
    let script = restorer(12, 340).unwrap_or_default();
    assert!(script.contains("scrollTo(12, 340)"));
    assert!(script.contains("\"load\""));
    assert_eq!(restorer(FARTHEST + 1, 0), None);
    assert_eq!(restorer(0, -FARTHEST - 1), None);
}

#[test]
fn the_observer_reports_the_reading_heading_through_ipc_alone() {
    let script = observer();
    assert!(script.contains("window.ipc"));
    assert!(script.contains("kind: \"heading\""));
    assert!(script.contains("height / 3"));
    assert!(script.contains("kind: \"scroll\""));
    assert!(script.contains("kind: \"pick\""));
    assert!(!script.contains("fetch("));
}

#[test]
fn the_observer_hands_a_live_page_its_own_messages_and_no_one_elses() {
    let script = observer();
    assert!(script.contains("event.source !== window"));
    assert!(script.contains("data.jsonrpc === \"2.0\""));
}

#[test]
fn the_marker_numbers_blocks_and_marks_each_thread_quote() {
    let nodes = ["Pipeline".to_owned(), "Acme renewal".to_owned()];
    let script = marker(
        &nodes,
        &[MarkThread {
            id: "t1".to_owned(),
            block: 2,
            quote: Some("say \"hi\"</script>".to_owned()),
        }],
        true,
    );
    assert!(script.contains(BLOCK_ATTRIBUTE));
    assert!(script.contains(r#""id":"t1","block":2"#));
    assert!(script.contains(r#"say \"hi\""#));
    assert!(script.contains(r#"const nodes = ["Pipeline","Acme renewal"];"#));
    assert!(!script.contains("__"));
    let bare = marker(&[], &[], false);
    assert!(bare.contains("const threads = [];"));
    assert!(bare.contains("const shown = false;"));
    let to = jump("Q3  pipeline", 1, 4);
    assert!(to.contains(r#"const wanted = "Q3 pipeline";"#));
    assert!(to.contains("const nth = 1;") && to.contains("const at = 4;"));
    assert!(to.contains("scrollIntoView"));
}

#[test]
fn a_live_page_message_passes_through_as_sent() {
    let raw = r#"{"jsonrpc":"2.0","id":1,"method":"ui/initialize"}"#;
    assert!(is_frame_message(raw));
    assert!(is_frame_message(
        r#"{"governance":"governance-live/1","type":"hello"}"#
    ));
    assert!(!is_frame_message(r#"{"kind":"press"}"#));
    let mut host = PaneHost::new(RecordingDriver::default());
    let load = Request::Load {
        html: "<p>a</p>".to_owned(),
        scripts: Scripts::Allowed,
    };
    assert_eq!(host.request(1, &load), Ok(()));
    host.driver_mut().queued.push(PaneEvent::Message {
        pane: 1,
        document: 1,
        payload: raw.to_owned(),
    });
    host.driver_mut().queued.push(PaneEvent::Message {
        pane: 1,
        document: 1,
        payload: r#"{"kind":"press"}"#.to_owned(),
    });
    let frame = Frame {
        pane: 1,
        document: 1,
    };
    assert_eq!(
        host.poll(),
        vec![
            Seen::Frame(frame, raw.to_owned()),
            Seen::Report(frame, Report::Press {}),
        ]
    );
}

#[test]
fn a_script_runs_only_in_a_loaded_pane() {
    let mut host = PaneHost::new(RecordingDriver::default());
    assert!(host.request(1, &Request::Run("1".to_owned())).is_err());
    let load = Request::Load {
        html: "<p>a</p>".to_owned(),
        scripts: Scripts::Blocked,
    };
    assert_eq!(host.request(2, &load), Ok(()));
    assert_eq!(host.request(2, &Request::Run("go()".to_owned())), Ok(()));
    assert!(host.driver().calls.contains(&DriverCall::Run {
        pane: 2,
        script: "go()".to_owned()
    }));
}
