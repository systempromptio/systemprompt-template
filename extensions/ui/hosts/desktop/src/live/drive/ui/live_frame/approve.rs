//! A write the instance holds for the viewer's approval (dynapps `bridge.js`
//! `callTool`, dynwork `live.tsx` `LivePrompt`): a call answered 428 on a
//! connector the viewer allowed waits for the approval card, one at a time,
//! naming what it would send; Allow asks the instance for a one-shot approval
//! of that call and sends the call again carrying it, and Don't allow answers
//! the frame that the viewer did not approve. A write is approved each time
//! it is made, so Always allow approves this call alone.

// JSON: MCP tool arguments, schema-less.
use serde_json::Value;
use systemprompt_identifiers::DocumentId;
use systemprompt_models::documents::live_pages::CallRequest;
use systemprompt_ui_views::drive::live_page::LiveIntent;

use super::super::super::super::LiveApp;
use super::flow::{ask, desk};
use super::router::{self, DENIED, FAILED};
use super::{LiveCall, LiveConsent, LiveDesk, LiveProblem, timing};

// Why: what the approval card names of a call, as dynapps' `summaryOf`.
const SUMMARY_KEYS: usize = 8;
const SUMMARY_CHARS: usize = 80;

pub(super) fn sent(d: &mut LiveDesk, frame: u64, request: &CallRequest) {
    d.sent.retain(|(f, _)| *f != frame);
    d.sent.push((frame, request.clone()));
}

fn request(d: &LiveDesk, frame: u64) -> Option<CallRequest> {
    d.sent
        .iter()
        .find(|(f, _)| *f == frame)
        .map(|(_, r)| r.clone())
}

// Why: a call's answer settles it; one held for approval waits instead.
// JSON: an MCP tool's input and result are free-form JSON.
#[must_use]
pub(super) fn held(app: &mut LiveApp, frame: u64, result: &Result<Value, LiveProblem>) -> bool {
    let d = desk(app);
    let waits = matches!(result, Err(LiveProblem::ApprovalRequired)) && d.consent.allows();
    match request(d, frame).filter(|_| waits) {
        Some(call) => {
            let tool = (call.server, call.tool);
            if !d.writes.contains(&tool) {
                d.writes.push(tool);
            }
            d.confirm.push(frame);
            true
        },
        None => {
            d.sent.retain(|(f, _)| *f != frame);
            false
        },
    }
}

#[must_use]
pub(super) fn waiting(d: &LiveDesk) -> Option<CallRequest> {
    d.confirm.first().and_then(|frame| request(d, *frame))
}

// JSON: an MCP tool's input and result are free-form JSON.
#[must_use]
pub(super) fn summary(input: Option<&Value>) -> Vec<(String, String)> {
    let Some(Value::Object(fields)) = input else {
        return Vec::new();
    };
    fields
        .iter()
        .take(SUMMARY_KEYS)
        .map(|(key, value)| {
            let said = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            let clipped: String = said.chars().take(SUMMARY_CHARS).collect();
            let more = said.chars().count() > SUMMARY_CHARS;
            (
                key.clone(),
                if more {
                    format!("{clipped}\u{2026}")
                } else {
                    clipped
                },
            )
        })
        .collect()
}

// Why: a press on the card answers the write it shows; with no write
// waiting, or consent still asked, the press is consent's.
#[must_use]
pub(super) fn answers(app: &mut LiveApp, intent: LiveIntent) -> bool {
    let d = desk(app);
    if d.confirm.is_empty() || d.consent == LiveConsent::Asking {
        return false;
    }
    match intent {
        LiveIntent::AllowOnce | LiveIntent::AllowAlways => answer(app, true),
        LiveIntent::Deny => answer(app, false),
        _ => return false,
    }
    true
}

fn answer(app: &mut LiveApp, allowed: bool) {
    let d = desk(app);
    let frame = d.confirm.remove(0);
    let (Some(document), Some(call)) = (d.document.clone(), request(d, frame)) else {
        return;
    };
    if !allowed {
        d.sent.retain(|(f, _)| *f != frame);
        d.outbox.push(router::refuse(
            frame,
            DENIED,
            "the viewer did not approve this call",
        ));
        return;
    }
    timing::started(d, frame);
    ask(
        app,
        LiveCall::Approve {
            document,
            frame,
            request: Box::new(call),
        },
    );
}

pub(super) fn approved(
    app: &mut LiveApp,
    document: &DocumentId,
    frame: u64,
    result: Result<String, LiveProblem>,
) {
    let d = desk(app);
    if d.document.as_ref() != Some(document) || !timing::settled(d, frame) {
        return;
    }
    let Some(mut call) = request(d, frame) else {
        return;
    };
    match result {
        Ok(approval) => {
            call.approval = Some(approval);
            sent(d, frame, &call);
            timing::started(d, frame);
            ask(
                app,
                LiveCall::Call {
                    document: document.clone(),
                    frame,
                    request: Box::new(call),
                },
            );
        },
        Err(problem) => {
            d.sent.retain(|(f, _)| *f != frame);
            d.outbox
                .push(router::refuse(frame, FAILED, &problem.to_string()));
        },
    }
}
