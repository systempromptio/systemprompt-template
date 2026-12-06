//! A write the instance holds for approval and the page runtime served: the
//! call answered 428 waits on the approval card naming what it sends, Allow
//! approves that call once and sends it again carrying the approval, Don't
//! allow answers the frame and runs nothing, a second write waits for the
//! first; the `user` capability and `permissions.state` read from the
//! viewer's permissions, a publish made against the loaded version and the
//! page loaded again, and Refresh data loading it again from the Drive.

use std::collections::BTreeMap;

use systemprompt_identifiers::{DocumentId, DocumentRevisionId, McpServerId, McpToolName, UserId};
use systemprompt_models::documents::live_pages::{
    ArtifactDeclaration, Capabilities, ConsentState, LivePagePermissions, LivePageViewer,
    McpDeclaration, ServerDeclaration, ServerName, UserDeclaration, UserScope,
};
use systemprompt_ui_views::drive::live_page::{LiveIntent, LivePrompt};

use super::super::super::super::tests::signed_in;
use super::super::super::super::{Effect, LiveApp};
use super::super::DriveUiEffect;
use super::flow::frame_message;
use super::router::DENIED;
use super::{LiveCall, LiveConsent, LiveHeard, LiveProblem, intent, on_event, page};

const VIEWER: &str = "user-me";

fn permissions() -> LivePagePermissions {
    LivePagePermissions {
        capabilities: Some(Capabilities {
            mcp: Some(McpDeclaration {
                servers: vec![ServerDeclaration {
                    server: McpServerId::new("crm"),
                    tools: vec![McpToolName::new("close_deal")],
                }],
            }),
            artifact: Some(ArtifactDeclaration { publish: None }),
            user: Some(UserDeclaration {
                scopes: vec![UserScope::Profile],
            }),
        }),
        contract_version: None,
        revision: Some(DocumentRevisionId::new("rev-1")),
        writer: true,
        viewer: LivePageViewer {
            id: UserId::new(VIEWER),
            name: "Me".to_owned(),
            email: Some("me@example.invalid".to_owned()),
            owner: true,
        },
        states: BTreeMap::from([("mcp:crm".to_owned(), ConsentState::Granted)]),
        servers: vec![ServerName {
            id: McpServerId::new("crm"),
            name: "CRM".to_owned(),
        }],
    }
}

fn doc() -> DocumentId {
    DocumentId::new("doc-live")
}

fn live_app() -> LiveApp {
    let mut app = signed_in();
    let d = &mut app.drive.ui.live;
    d.document = Some(doc());
    d.permissions = Some(permissions());
    d.consent = LiveConsent::Always;
    app
}

fn calls(app: &mut LiveApp) -> Vec<LiveCall> {
    app.take_effects()
        .into_iter()
        .filter_map(|e| match e {
            Effect::DriveUi(DriveUiEffect::Live(call)) => Some(call),
            _ => None,
        })
        .collect()
}

fn write(app: &mut LiveApp, id: u64) {
    frame_message(
        app,
        &format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"server":"crm","name":"close_deal","arguments":{{"deal":"Acme","note":"{long}"}}}}}}"#,
            long = "x".repeat(120)
        ),
    );
    assert_eq!(calls(app).len(), 1, "the write goes to the broker once");
    on_event(
        app,
        LiveHeard::Called {
            document: doc(),
            frame: id,
            result: Err(LiveProblem::ApprovalRequired),
        },
    );
}

fn prompt(app: &LiveApp) -> Option<LivePrompt> {
    page(app, (&doc(), "Pipeline"), "Ana".to_owned()).prompt
}

fn runtime(app: &mut LiveApp, id: u64, method: &str, params: &str) -> String {
    frame_message(
        app,
        &format!(
            r#"{{"governance":"governance-live/1","type":"request","id":{id},"method":"{method}","params":{params}}}"#
        ),
    );
    app.drive.ui.live.outbox.pop().unwrap_or_default()
}

#[test]
fn a_held_write_waits_on_the_card_and_allow_approves_that_call_once() {
    let mut app = live_app();
    write(&mut app, 7);
    assert!(
        app.drive.ui.live.outbox.is_empty(),
        "the frame is not answered yet"
    );
    let Some(LivePrompt::Confirm {
        tool,
        summary,
        connector,
        ..
    }) = prompt(&app)
    else {
        panic!("the approval card shows");
    };
    assert_eq!(tool.as_str(), "close_deal");
    assert!(!connector);
    assert_eq!(summary[0], ("deal".to_owned(), "Acme".to_owned()));
    assert_eq!(summary[1].1.chars().count(), 81, "a long value is clipped");
    let shown = page(&app, (&doc(), "Pipeline"), "Ana".to_owned());
    assert!(shown.servers[0].tools[0].writes);
    intent(&mut app, LiveIntent::AllowOnce);
    assert_eq!(
        app.drive.ui.live.consent,
        LiveConsent::Always,
        "consent is untouched"
    );
    let asked = calls(&mut app);
    assert!(matches!(&asked[..], [LiveCall::Approve { frame: 7, .. }]));
    on_event(
        &mut app,
        LiveHeard::Approved {
            document: doc(),
            frame: 7,
            result: Ok("one-shot".to_owned()),
        },
    );
    let again = calls(&mut app);
    let [
        LiveCall::Call {
            frame: 7, request, ..
        },
    ] = &again[..]
    else {
        panic!("the call is sent again: {again:?}");
    };
    assert_eq!(request.approval.as_deref(), Some("one-shot"));
    on_event(
        &mut app,
        LiveHeard::Called {
            document: doc(),
            frame: 7,
            result: Ok(serde_json::json!({"closed": true})),
        },
    );
    let reply = app.drive.ui.live.outbox.pop().unwrap_or_default();
    assert!(reply.contains(r#""id":7"#) && reply.contains("closed"));
    assert!(prompt(&app).is_none());
}

#[test]
fn dont_allow_answers_the_frame_and_runs_nothing_and_a_second_write_waits() {
    let mut app = live_app();
    write(&mut app, 7);
    write(&mut app, 8);
    intent(&mut app, LiveIntent::Deny);
    assert!(calls(&mut app).is_empty());
    assert_eq!(app.drive.ui.live.consent, LiveConsent::Always);
    let refused = app.drive.ui.live.outbox.pop().unwrap_or_default();
    assert!(refused.contains(r#""id":7"#) && refused.contains(&DENIED.to_string()));
    assert!(
        matches!(prompt(&app), Some(LivePrompt::Confirm { .. })),
        "the second shows"
    );
    intent(&mut app, LiveIntent::AllowAlways);
    assert!(matches!(
        &calls(&mut app)[..],
        [LiveCall::Approve { frame: 8, .. }]
    ));
    assert!(prompt(&app).is_none());
}

#[test]
fn the_user_capability_and_permissions_state_come_from_the_viewers_permissions() {
    let mut app = live_app();
    frame_message(
        &mut app,
        r#"{"governance":"governance-live/1","type":"hello"}"#,
    );
    let hello = app.drive.ui.live.outbox.pop().unwrap_or_default();
    assert!(hello.contains(r#""served":["permissions","user","artifact"]"#));
    let can = runtime(&mut app, 1, "user.can", r#"{"capability":"files.write"}"#);
    assert!(can.contains(r#""result":true"#));
    let cannot = runtime(&mut app, 2, "user.can", r#"{"capability":"files.delete"}"#);
    assert!(cannot.contains(r#""result":false"#));
    let me = runtime(&mut app, 3, "user.me", "{}");
    assert!(me.contains(r#""name":"Me""#) && me.contains(r#""email":null"#));
    assert!(me.contains(r#""isOwner":true"#) && me.contains(r#""canEdit":true"#));
    let state = runtime(&mut app, 4, "permissions.state", r#"{"name":"mcp"}"#);
    assert!(state.contains(r#""result":"granted""#));
    assert!(!app.drive.ui.live.withheld);
}

#[test]
fn a_publish_lands_against_the_loaded_version_and_the_page_loads_again() {
    let mut app = live_app();
    frame_message(
        &mut app,
        r#"{"governance":"governance-live/1","type":"request","id":5,"method":"artifact.publish","params":{"html":"<p>v2</p>"}}"#,
    );
    let asked = calls(&mut app);
    let [
        LiveCall::Publish {
            id: 5, html, base, ..
        },
    ] = &asked[..]
    else {
        panic!("the publish goes to the instance: {asked:?}");
    };
    assert_eq!((html.as_str(), base.as_str()), ("<p>v2</p>", "rev-1"));
    on_event(
        &mut app,
        LiveHeard::Published {
            document: doc(),
            id: 5,
            result: Ok("rev-2".to_owned()),
        },
    );
    let d = &app.drive.ui.live;
    assert!(d.outbox.iter().any(|r| r.contains(r#""version":"rev-2""#)));
    assert_eq!(
        d.permissions
            .as_ref()
            .and_then(|p| p.revision.as_ref())
            .map(DocumentRevisionId::as_str),
        Some("rev-2")
    );
    assert!(d.reload);
    assert!(matches!(&calls(&mut app)[..], [LiveCall::Source(_)]));
    if let Some(p) = app.drive.ui.live.permissions.as_mut() {
        p.capabilities = None;
    }
    let refused = runtime(&mut app, 6, "artifact.publish", r#"{"html":"<p>v3</p>"}"#);
    assert!(refused.contains("not_granted"));
}

#[test]
fn refresh_data_loads_the_page_again_from_the_drive() {
    let mut app = live_app();
    app.drive.ui.live.source = Some("<p>v1</p>".to_owned());
    app.drive.ui.live.loaded = true;
    intent(&mut app, LiveIntent::Refresh);
    let d = &app.drive.ui.live;
    assert!(d.reload && !d.loaded && d.source.is_none());
    assert_eq!(d.consent, LiveConsent::Always);
    assert!(matches!(&calls(&mut app)[..], [LiveCall::Source(_)]));
}
