//! The live page through the window's web pane: a load once the source is
//! read, the frame's raw messages reaching the router and its replies posted
//! back, the size it says, a heartbeat for a long call and the budget past
//! which it fails, the runtime withheld, the block numbers and the scroll
//! restored on each load, and the window's own pane host reached by a poll.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use systemprompt_identifiers::{DocumentId, McpServerId, McpToolName, UserId};
use systemprompt_models::documents::live_pages::{
    Capabilities, ConsentState, LivePagePermissions, LivePageViewer, McpDeclaration,
    ServerDeclaration, ServerName,
};

use super::super::super::super::tests::signed_in;
use super::super::super::super::{Effect, LiveApp};
use super::super::DriveUiEffect;
use super::flow::frame_message;
use super::pane::{serve, serve_with};
use super::router::TIMEOUT;
use super::{LiveCall, LiveConsent, timing};
use crate::live::destinations::drive::OpenDocument;
use crate::platform::webview::driver::{DriverFault, PaneDriver, PaneEvent, PaneHost};
use crate::platform::webview::fake::{DriverCall, RecordingDriver};
use crate::platform::webview::pane::Bounds;
use crate::platform::webview::slot::LiveSlot;
use crate::platform::webview::window;

const VIEWER: &str = "user-me";
const INIT: &str = r#"{"jsonrpc":"2.0","id":1,"method":"ui/initialize"}"#;

fn granted() -> LivePagePermissions {
    LivePagePermissions {
        capabilities: Some(Capabilities {
            mcp: Some(McpDeclaration {
                servers: vec![ServerDeclaration {
                    server: McpServerId::new("crm"),
                    tools: vec![McpToolName::new("find_account")],
                }],
            }),
            artifact: None,
            user: None,
        }),
        contract_version: None,
        revision: None,
        writer: false,
        viewer: LivePageViewer {
            id: UserId::new(VIEWER),
            name: "Me".to_owned(),
            email: None,
            owner: false,
        },
        states: BTreeMap::from([("mcp:crm".to_owned(), ConsentState::Granted)]),
        servers: vec![ServerName {
            id: McpServerId::new("crm"),
            name: "CRM".to_owned(),
        }],
    }
}

fn live_app() -> LiveApp {
    let mut app = signed_in();
    let d = &mut app.drive.ui.live;
    d.document = Some(DocumentId::new("doc-live"));
    d.source = Some("<h1 id=a>Pipeline</h1>".to_owned());
    d.permissions = Some(granted());
    d.consent = LiveConsent::Always;
    app.drive.open = Some(OpenDocument {
        id: DocumentId::new("doc-live"),
        name: "Pipeline".to_owned(),
        read: None,
    });
    app.drive.ui.live_slot = LiveSlot::new(true);
    app
}

fn posts(host: &PaneHost<RecordingDriver>) -> Vec<String> {
    host.driver()
        .calls
        .iter()
        .filter_map(|c| match c {
            DriverCall::Post { message, .. } => Some(message.clone()),
            _ => None,
        })
        .collect()
}

fn message(payload: &str) -> PaneEvent {
    PaneEvent::Message {
        pane: 1,
        document: 1,
        payload: payload.to_owned(),
    }
}

#[test]
fn a_read_page_loads_and_its_raw_message_reaches_the_router() {
    let mut app = live_app();
    let mut host = PaneHost::new(RecordingDriver::default());
    serve_with(&mut app, &mut host);
    assert!(host.driver().calls.iter().any(|c| matches!(
        c,
        DriverCall::Navigate { html, .. } if html.contains("Pipeline")
    )));
    host.driver_mut().queued.push(message(INIT));
    serve_with(&mut app, &mut host);
    let replies = posts(&host);
    assert_eq!(replies.len(), 1);
    assert!(replies[0].contains("\"protocolVersion\""));
    assert!(replies[0].contains("\"budgetMs\":130000"));
    assert!(replies[0].contains("systemprompt.io"));
}

#[test]
fn each_load_numbers_the_blocks_and_a_reload_restores_the_scroll() {
    let mut app = live_app();
    app.drive.ui.live.kept_scroll = Some((DocumentId::new("doc-live"), (0, 420)));
    let mut host = PaneHost::new(RecordingDriver::default());
    serve_with(&mut app, &mut host);
    host.driver_mut().queued.push(PaneEvent::Loaded {
        pane: 1,
        document: 1,
    });
    host.driver_mut()
        .queued
        .push(message(r#"{"kind":"heading","id":"a"}"#));
    serve_with(&mut app, &mut host);
    let scripts: Vec<&String> = host
        .driver()
        .calls
        .iter()
        .filter_map(|c| match c {
            DriverCall::Run { script, .. } => Some(script),
            _ => None,
        })
        .collect();
    assert!(scripts.iter().any(|s| s.contains("data-dynwork-block")));
    assert!(scripts.iter().any(|s| s.contains("scrollTo(0, 420)")));
    assert_eq!(app.drive.ui.live.heading.as_deref(), Some("a"));
}

#[test]
fn the_frame_says_its_size_and_the_runtime_is_withheld() {
    let mut app = live_app();
    frame_message(
        &mut app,
        r#"{"jsonrpc":"2.0","method":"ui/notifications/size-changed","params":{"height":640.4}}"#,
    );
    assert_eq!(app.drive.ui.live.height, Some(640));
    frame_message(
        &mut app,
        r#"{"governance":"governance-live/1","type":"request","id":9,"method":"viewer.get"}"#,
    );
    let d = &app.drive.ui.live;
    assert!(d.withheld);
    assert!(
        d.outbox
            .iter()
            .any(|r| r.contains("\"withheld\"") && r.contains("\"id\":9"))
    );
}

#[test]
fn a_long_call_beats_and_one_past_the_budget_fails_and_its_answer_is_dropped() {
    let mut app = live_app();
    frame_message(
        &mut app,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"server":"crm","name":"find_account"}}"#,
    );
    let sent = app.take_effects().into_iter().any(|e| {
        matches!(
            e,
            Effect::DriveUi(DriveUiEffect::Live(LiveCall::Call { frame: 5, .. }))
        )
    });
    assert!(sent);
    timing::tick(&mut app.drive.ui.live, 31.0);
    assert!(
        app.drive
            .ui
            .live
            .outbox
            .iter()
            .any(|r| r.contains("notifications/progress"))
    );
    timing::tick(&mut app.drive.ui.live, 131.0);
    assert!(
        app.drive
            .ui
            .live
            .outbox
            .iter()
            .any(|r| r.contains(&TIMEOUT.to_string()))
    );
    assert!(!timing::settled(&mut app.drive.ui.live, 5));
}

#[derive(Default)]
struct Shared {
    queued: Vec<PaneEvent>,
    posted: Vec<String>,
}

struct SharedDriver(Rc<RefCell<Shared>>);

impl PaneDriver for SharedDriver {
    fn create(&mut self, _: u32, _: &str, _: Bounds) -> Result<(), DriverFault> {
        Ok(())
    }

    fn move_to(&mut self, _: u32, _: Bounds) -> Result<(), DriverFault> {
        Ok(())
    }

    fn navigate(&mut self, _: u32, _: u64, _: &str) -> Result<(), DriverFault> {
        Ok(())
    }

    fn post(&mut self, _: u32, message: &str) -> Result<(), DriverFault> {
        self.0.borrow_mut().posted.push(message.to_owned());
        Ok(())
    }

    fn run(&mut self, _: u32, _: &str) -> Result<(), DriverFault> {
        Ok(())
    }

    fn close(&mut self, _: u32) {}

    fn events(&mut self) -> Vec<PaneEvent> {
        std::mem::take(&mut self.0.borrow_mut().queued)
    }
}

#[test]
fn the_window_poll_delivers_a_pane_message_to_the_router() {
    let shared = Rc::new(RefCell::new(Shared::default()));
    window::install(Box::new(SharedDriver(Rc::clone(&shared))));
    let mut app = live_app();
    serve(&mut app, 0.0);
    shared.borrow_mut().queued.push(message(INIT));
    serve(&mut app, 0.1);
    window::release();
    let posted = shared.borrow().posted.clone();
    assert_eq!(posted.len(), 1);
    assert!(posted[0].contains("\"id\":1"));
}

#[test]
fn the_pane_closes_once_the_live_page_is_no_longer_open() {
    let mut app = live_app();
    let mut host = PaneHost::new(RecordingDriver::default());
    serve_with(&mut app, &mut host);
    app.drive.open = None;
    serve_with(&mut app, &mut host);
    assert!(
        host.driver()
            .calls
            .iter()
            .any(|c| matches!(c, DriverCall::Close { pane: 1 }))
    );
}
