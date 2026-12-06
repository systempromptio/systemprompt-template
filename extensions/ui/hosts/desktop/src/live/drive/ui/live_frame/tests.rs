//! A live page over the seam fake: it declares, asks consent once, makes a
//! call through the seam whose answer returns to the frame, stops at the call
//! limit, refuses an undeclared tool, and a denied page makes no call.

use std::collections::BTreeMap;
use std::sync::Mutex;

use systemprompt_identifiers::{DocumentId, McpServerId, McpToolName, UserId};
use systemprompt_models::documents::live_pages::{
    CallRequest, Capabilities, ConsentDecision, ConsentState, DecideRequest, LivePagePermissions,
    LivePageViewer, McpDeclaration, ServerDeclaration, ServerName,
};
use systemprompt_ui_views::drive::live_page::{LiveGrant, LiveIntent, LivePrompt};
use tokio::runtime::{Builder, Runtime};

use super::super::super::super::tests::signed_in;
use super::super::super::super::{Effect, Event, LiveApp};
use super::super::{DriveUiEffect, DriveUiEvent};
use super::flow::{frame_message, take_outbox};
use super::router::{DENIED, LIMIT, UNDECLARED};
use super::seam::{CallAnswer, LivePageSeam, LiveProblem, SeamFuture, carry};
use super::{CALL_LIMIT, LiveConsent, intent, opened, page};

const VIEWER: &str = "user-me";

struct FakeSeam {
    states: BTreeMap<String, ConsentState>,
    revoked: Mutex<Vec<String>>,
    calls: Mutex<Vec<CallRequest>>,
    decisions: Mutex<Vec<DecideRequest>>,
}

fn permissions(states: BTreeMap<String, ConsentState>) -> LivePagePermissions {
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
        states,
        servers: vec![ServerName {
            id: McpServerId::new("crm"),
            name: "CRM".to_owned(),
        }],
    }
}

impl LivePageSeam for FakeSeam {
    fn permissions(&self, _: &DocumentId) -> SeamFuture<'_, LivePagePermissions> {
        let answer = permissions(self.states.clone());
        Box::pin(async move { Ok(answer) })
    }

    fn decide(&self, _: &DocumentId, decide: DecideRequest) -> SeamFuture<'_, LivePagePermissions> {
        self.decisions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(decide);
        let answer = permissions(self.states.clone());
        Box::pin(async move { Ok(answer) })
    }

    fn call(&self, _: &DocumentId, request: CallRequest) -> SeamFuture<'_, CallAnswer> {
        let n = {
            let mut held = self
                .calls
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            held.push(request);
            held.len()
        };
        Box::pin(async move { Ok::<_, LiveProblem>(serde_json::Value::from(n)) })
    }

    fn revoke(&self, _: &DocumentId, scope: &str) -> SeamFuture<'_, LivePagePermissions> {
        self.revoked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(scope.to_owned());
        let answer = permissions(BTreeMap::new());
        Box::pin(async move { Ok(answer) })
    }
}

struct Rig {
    app: LiveApp,
    seam: FakeSeam,
    rt: Runtime,
    doc: DocumentId,
}

impl Rig {
    fn new(states: BTreeMap<String, ConsentState>) -> Self {
        let mut rig = Self {
            app: signed_in(),
            seam: FakeSeam {
                states,
                revoked: Mutex::new(Vec::new()),
                calls: Mutex::new(Vec::new()),
                decisions: Mutex::new(Vec::new()),
            },
            rt: Builder::new_current_thread()
                .build()
                .unwrap_or_else(|e| panic!("{e}")),
            doc: DocumentId::new("doc-live"),
        };
        opened(&mut rig.app, rig.doc.clone());
        rig.pump();
        rig
    }

    fn pump(&mut self) {
        for _ in 0..8 {
            let calls: Vec<_> = self
                .app
                .take_effects()
                .into_iter()
                .filter_map(|e| match e {
                    Effect::DriveUi(DriveUiEffect::Live(call)) => Some(call),
                    _ => None,
                })
                .collect();
            if calls.is_empty() {
                return;
            }
            for call in calls {
                let heard = self.rt.block_on(carry(&self.seam, call));
                self.app.on(Event::DriveUi(DriveUiEvent::Live(heard)));
            }
        }
    }

    fn call(&mut self, id: u64, tool: &str) {
        let message = format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"server":"crm","name":"{tool}","arguments":{{"q":"acme"}}}}}}"#
        );
        frame_message(&mut self.app, &message);
        self.pump();
    }

    fn made(&self) -> usize {
        self.seam.calls.lock().map_or(0, |c| c.len())
    }
}

fn code(reply: &str) -> Option<i64> {
    let v: serde_json::Value = serde_json::from_str(reply).ok()?;
    v.get("error")?.get("code")?.as_i64()
}

#[test]
fn a_declared_page_asks_consent_once_and_its_call_returns_to_the_frame() {
    let mut rig = Rig::new(BTreeMap::new());
    assert_eq!(rig.app.drive.ui.live.consent, LiveConsent::Asking);
    let shown = page(&rig.app, (&rig.doc, "Accounts"), "Ana".to_owned());
    assert_eq!(shown.servers[0].name, "CRM");
    assert!(matches!(shown.prompt, Some(LivePrompt::Consent { .. })));
    rig.call(1, "find_account");
    assert_eq!(rig.made(), 0);
    intent(&mut rig.app, LiveIntent::AllowAlways);
    rig.pump();
    assert_eq!(rig.made(), 1);
    let decided = rig
        .seam
        .decisions
        .lock()
        .map(|d| d.clone())
        .unwrap_or_default();
    assert_eq!(decided.len(), 1);
    assert_eq!(decided[0].decision, ConsentDecision::Granted);
    let replies = take_outbox(&mut rig.app);
    assert_eq!(replies.len(), 1);
    assert!(replies[0].contains(r#""id":1"#) && replies[0].contains(r#""result":1"#));
    rig.call(2, "find_account");
    assert_eq!(rig.made(), 2);
    let shown = page(&rig.app, (&rig.doc, "Accounts"), "Ana".to_owned());
    assert!(shown.prompt.is_none());
}

#[test]
fn calls_stop_at_the_page_limit() {
    let mut rig = Rig::new(BTreeMap::from([("mcp".to_owned(), ConsentState::Granted)]));
    assert_eq!(rig.app.drive.ui.live.consent, LiveConsent::Always);
    for id in 0..u64::from(CALL_LIMIT) {
        rig.call(id, "find_account");
    }
    assert_eq!(rig.made(), CALL_LIMIT as usize);
    take_outbox(&mut rig.app);
    rig.call(999, "find_account");
    assert_eq!(rig.made(), CALL_LIMIT as usize);
    let replies = take_outbox(&mut rig.app);
    assert_eq!(
        replies.iter().filter_map(|r| code(r)).collect::<Vec<_>>(),
        vec![i64::from(LIMIT)]
    );
}

#[test]
fn a_denied_page_makes_no_call() {
    let mut rig = Rig::new(BTreeMap::new());
    rig.call(1, "find_account");
    intent(&mut rig.app, LiveIntent::Deny);
    rig.pump();
    rig.call(2, "find_account");
    assert_eq!(rig.made(), 0);
    let decided = rig
        .seam
        .decisions
        .lock()
        .map(|d| d.clone())
        .unwrap_or_default();
    assert_eq!(decided[0].decision, ConsentDecision::Denied);
    let codes: Vec<_> = take_outbox(&mut rig.app)
        .iter()
        .filter_map(|r| code(r))
        .collect();
    assert_eq!(codes, vec![i64::from(DENIED), i64::from(DENIED)]);
}

#[test]
fn a_page_denied_before_never_asks_and_an_undeclared_tool_is_refused() {
    let mut rig = Rig::new(BTreeMap::from([(
        "mcp:crm".to_owned(),
        ConsentState::Denied,
    )]));
    assert_eq!(rig.app.drive.ui.live.consent, LiveConsent::Denied);
    let shown = page(&rig.app, (&rig.doc, "Accounts"), "Ana".to_owned());
    assert!(shown.prompt.is_none());
    rig.call(1, "delete_everything");
    assert_eq!(rig.made(), 0);
    let codes: Vec<_> = take_outbox(&mut rig.app)
        .iter()
        .filter_map(|r| code(r))
        .collect();
    assert_eq!(codes, vec![i64::from(UNDECLARED)]);
}

#[test]
fn the_frame_is_told_what_it_may_call_and_a_malformed_message_is_dropped() {
    let mut rig = Rig::new(BTreeMap::new());
    frame_message(
        &mut rig.app,
        r#"{"jsonrpc":"2.0","id":7,"method":"ui/initialize"}"#,
    );
    frame_message(&mut rig.app, "not json");
    frame_message(&mut rig.app, r#"{"jsonrpc":"2.0","id":8,"method":"size"}"#);
    let replies = take_outbox(&mut rig.app);
    assert_eq!(replies.len(), 2);
    assert!(replies[0].contains("governance-live/1") && replies[0].contains("crm"));
    assert_eq!(code(&replies[1]), Some(-32601));
}

#[test]
fn forgetting_a_connector_revokes_it_and_the_page_asks_again() {
    let granted = BTreeMap::from([("mcp:crm".to_owned(), ConsentState::Granted)]);
    let mut rig = Rig::new(granted);
    let shown = page(&rig.app, (&rig.doc, "Pipeline"), "Ana".to_owned());
    assert_eq!(shown.servers[0].grant, LiveGrant::Granted);
    assert_eq!(shown.prompt, None);
    intent(&mut rig.app, LiveIntent::Revoke(0));
    rig.pump();
    let revoked = rig
        .seam
        .revoked
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    assert_eq!(revoked, ["mcp:crm"]);
    assert_eq!(rig.app.drive.ui.live.consent, LiveConsent::Asking);
    let shown = page(&rig.app, (&rig.doc, "Pipeline"), "Ana".to_owned());
    assert_eq!(shown.servers[0].grant, LiveGrant::AskFirst);
    assert!(matches!(shown.prompt, Some(LivePrompt::Consent { .. })));
}

#[test]
fn the_palette_entry_forgets_the_first_connector_through_the_host() {
    let mut rig = Rig::new(BTreeMap::from([(
        "mcp:crm".to_owned(),
        ConsentState::Granted,
    )]));
    let table = systemprompt_ui_views::drive::live_page::live_bindings(rig.app.locale);
    let forget = LiveIntent::Revoke(0);
    assert!(table.iter().any(|b| b.intent(None) == Some(forget)));
    super::super::keys::live(&mut rig.app, forget);
    rig.pump();
    let revoked = rig.seam.revoked.lock().map(|v| v.to_vec());
    assert_eq!(revoked.ok(), Some(vec!["mcp:crm".to_owned()]));
}
