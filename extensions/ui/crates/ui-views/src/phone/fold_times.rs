//! What a conversation's records do not carry and its events do: when each
//! message and tool call started and ended, and what each tool returned,
//! by their ids.

use std::collections::BTreeMap;

use systemprompt_mobile::{AgUiEvent, SessionEvent, ToolCallResultPayload};

use super::transcript_fold::ms;

/// When each message and tool call started, and what each tool returned,
/// read from a session's events by their ids.
#[derive(Debug, Default)]
pub(super) struct Times {
    pub started: BTreeMap<String, i64>,
    pub ended: BTreeMap<String, i64>,
    pub outputs: BTreeMap<String, String>,
}

pub(super) fn times(events: &[SessionEvent]) -> Times {
    let mut times = Times::default();
    for event in events {
        let at = ms(event.at);
        match event.agui() {
            Some(AgUiEvent::TextMessageStart { payload, .. }) => {
                times
                    .started
                    .entry(payload.message_id.as_str().to_owned())
                    .or_insert(at);
            },
            Some(AgUiEvent::TextMessageEnd { payload, .. }) => {
                times
                    .ended
                    .insert(payload.message_id.as_str().to_owned(), at);
            },
            Some(AgUiEvent::ToolCallStart { payload, .. }) => {
                times
                    .started
                    .entry(payload.tool_call_id.as_str().to_owned())
                    .or_insert(at);
            },
            Some(AgUiEvent::ToolCallResult { payload, .. }) => {
                let id = payload.tool_call_id.as_str().to_owned();
                times.ended.insert(id.clone(), at);
                times.outputs.insert(id, shown(&payload));
            },
            _ => {},
        }
    }
    times
}


// Why: a result is shown as the text it is, or as its JSON when it is not
// text.
pub(super) fn shown(result: &ToolCallResultPayload) -> String {
    result
        .content
        .as_str()
        .map_or_else(|| result.content.to_string(), str::to_owned)
}
