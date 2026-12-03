//! A live page's flow: opened, consent asked and answered, the frame's
//! calls held, sent or refused, and the answers queued for the frame.

use systemprompt_identifiers::{DocumentId, McpServerId, McpToolName};
use systemprompt_models::documents::live_pages::{
    CallRequest, ConsentDecision, ConsentState, LivePagePermissions,
};
use systemprompt_ui_views::drive::live_page::{
    LiveIntent, LivePage, LivePrompt, LiveServer, LiveTool,
};

use super::super::super::super::{Effect, LiveApp};
use super::super::super::actions::DriveRequest;
use super::super::DriveUiEffect;
use super::router::{
    self, DENIED, FAILED, FrameCall, FrameMessage, Initialized, LIMIT, PROTOCOL, UNDECLARED,
    UNKNOWN,
};
use super::{CALL_LIMIT, LiveCall, LiveConsent, LiveDesk, LiveHeard};

const fn desk(app: &mut LiveApp) -> &mut LiveDesk {
    &mut app.drive.ui.live
}

fn ask(app: &mut LiveApp, call: LiveCall) {
    app.push(Effect::DriveUi(DriveUiEffect::Live(call)));
}

pub(crate) fn opened(app: &mut LiveApp, document: DocumentId) {
    if desk(app).document.as_ref() == Some(&document) {
        return;
    }
    *desk(app) = LiveDesk {
        document: Some(document.clone()),
        ..LiveDesk::default()
    };
    ask(app, LiveCall::Permissions(document));
}

fn declared(p: &LivePagePermissions) -> Vec<(McpServerId, Vec<McpToolName>)> {
    p.capabilities
        .as_ref()
        .and_then(|c| c.mcp.as_ref())
        .map(|m| {
            m.servers
                .iter()
                .map(|s| (s.server.clone(), s.tools.clone()))
                .collect()
        })
        .unwrap_or_default()
}

fn standing(p: &LivePagePermissions) -> LiveConsent {
    let servers = declared(p);
    if servers.is_empty() {
        return LiveConsent::Always;
    }
    let state = |scope: &str| p.states.get(scope).copied();
    if state("mcp") == Some(ConsentState::Denied)
        || servers
            .iter()
            .any(|(s, _)| state(&format!("mcp:{}", s.as_str())) == Some(ConsentState::Denied))
    {
        return LiveConsent::Denied;
    }
    let granted = state("mcp") == Some(ConsentState::Granted)
        || servers
            .iter()
            .all(|(s, _)| state(&format!("mcp:{}", s.as_str())) == Some(ConsentState::Granted));
    if granted {
        LiveConsent::Always
    } else {
        LiveConsent::Asking
    }
}

fn post(app: &mut LiveApp, reply: String) {
    desk(app).outbox.push(reply);
}

fn route(app: &mut LiveApp, call: FrameCall) {
    let d = desk(app);
    let Some(document) = d.document.clone() else {
        return;
    };
    let listed = d.permissions.as_ref().is_some_and(|p| {
        declared(p)
            .iter()
            .any(|(s, tools)| s == &call.server && tools.contains(&call.tool))
    });
    if d.permissions.is_some() && !listed {
        return post(
            app,
            router::refuse(call.id, UNDECLARED, "the page does not declare this tool"),
        );
    }
    match d.consent {
        LiveConsent::Denied => post(
            app,
            router::refuse(call.id, DENIED, "the viewer denied this page"),
        ),
        LiveConsent::Reading | LiveConsent::Asking => d.waiting.push(call),
        LiveConsent::Once | LiveConsent::Always if d.calls >= CALL_LIMIT => {
            post(
                app,
                router::refuse(call.id, LIMIT, "the page has made all the calls it may"),
            );
        },
        LiveConsent::Once | LiveConsent::Always => {
            d.calls += 1;
            let request = CallRequest {
                server: call.server,
                tool: call.tool,
                input: call.arguments,
                approval: None,
                cache: None,
            };
            ask(
                app,
                LiveCall::Call {
                    document,
                    frame: call.id,
                    request: Box::new(request),
                },
            );
        },
    }
}

fn flush(app: &mut LiveApp) {
    let waiting = std::mem::take(&mut desk(app).waiting);
    for call in waiting {
        route(app, call);
    }
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the web pane hands a frame's messages here and takes the replies once its message router lands; no pane loads in this build"
    )
)]
pub(crate) fn frame_message(app: &mut LiveApp, payload: &str) {
    match router::parse(payload) {
        Some(FrameMessage::Initialize { id }) => {
            let d = &app.drive.ui.live;
            let servers = d.permissions.as_ref().map(declared).unwrap_or_default();
            let said = Initialized {
                protocol: PROTOCOL,
                servers: servers.iter().map(|(s, _)| s).collect(),
                calls_left: CALL_LIMIT.saturating_sub(d.calls),
            };
            let reply = router::reply(id, &said);
            post(app, reply);
        },
        Some(FrameMessage::Call(call)) => route(app, call),
        Some(FrameMessage::Unknown { id }) => {
            post(app, router::refuse(id, UNKNOWN, "unknown method"));
        },
        None => tracing::debug!("a live frame sent a message that does not parse"),
    }
}

fn decide(app: &mut LiveApp, consent: LiveConsent, decision: Option<ConsentDecision>) {
    desk(app).consent = consent;
    if let (Some(decision), Some(document)) = (decision, desk(app).document.clone()) {
        ask(app, LiveCall::Decide { document, decision });
    }
    flush(app);
}

pub(crate) fn intent(app: &mut LiveApp, intent: LiveIntent) {
    match intent {
        LiveIntent::AllowOnce => decide(app, LiveConsent::Once, None),
        LiveIntent::AllowAlways => decide(app, LiveConsent::Always, Some(ConsentDecision::Granted)),
        LiveIntent::Deny => decide(app, LiveConsent::Denied, Some(ConsentDecision::Denied)),
        LiveIntent::Retry => {
            if let Some(id) = app.drive.open.as_ref().map(|o| o.id.clone()) {
                desk(app).document = None;
                opened(app, id.clone());
                app.push(Effect::DriveAction(DriveRequest::Open(id)));
            }
        },
    }
}

pub(crate) fn on_event(app: &mut LiveApp, heard: LiveHeard) {
    match heard {
        LiveHeard::Permissions { document, result } => {
            if desk(app).document.as_ref() != Some(&document) {
                return;
            }
            match result {
                Ok(p) => {
                    let d = desk(app);
                    d.consent = standing(&p);
                    d.permissions = Some(*p);
                    d.problem = None;
                    if d.consent != LiveConsent::Asking {
                        flush(app);
                    }
                },
                Err(problem) => desk(app).problem = Some(problem),
            }
        },
        LiveHeard::Decided { result, .. } => {
            if let Err(problem) = result {
                tracing::warn!(%problem, "a live page's consent was not recorded");
            }
        },
        LiveHeard::Called {
            document,
            frame,
            result,
        } => {
            if desk(app).document.as_ref() != Some(&document) {
                return;
            }
            let reply = match result {
                Ok(answer) => router::reply(frame, &answer),
                Err(problem) => router::refuse(frame, FAILED, &problem.to_string()),
            };
            post(app, reply);
        },
    }
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the web pane hands a frame's messages here and takes the replies once its message router lands; no pane loads in this build"
    )
)]
pub(crate) fn take_outbox(app: &mut LiveApp) -> Vec<String> {
    std::mem::take(&mut desk(app).outbox)
}

#[must_use]
pub(crate) fn page(
    app: &LiveApp,
    (document, name): (&DocumentId, &str),
    publisher: String,
) -> LivePage {
    let d = &app.drive.ui.live;
    let p = d
        .permissions
        .as_ref()
        .filter(|_| d.document.as_ref() == Some(document));
    let named = |id: &McpServerId| {
        p.and_then(|p| p.servers.iter().find(|s| &s.id == id))
            .map_or_else(|| id.as_str().to_owned(), |s| s.name.clone())
    };
    let servers: Vec<LiveServer> = p
        .map(declared)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, tools)| LiveServer {
            name: named(&id),
            tools: tools
                .into_iter()
                .map(|name| LiveTool {
                    name,
                    writes: false,
                })
                .collect(),
            id,
        })
        .collect();
    let prompt = (d.consent == LiveConsent::Asking).then(|| LivePrompt::Consent {
        servers: servers.iter().map(|s| s.id.clone()).collect(),
    });
    LivePage {
        locale: app.locale,
        document: document.clone(),
        name: name.to_owned(),
        publisher,
        servers,
        prompt,
        frame: super::super::live_frame(app.drive.ui.live_slot.view()),
    }
}
