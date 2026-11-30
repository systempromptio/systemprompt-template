//! The fold's last step: its working messages given the store's ids, made
//! from what each stands for, and turned into core's messages and parts,
//! each tool call with the state its arguments, end and result say.

use systemprompt_screens::store::{
    AssistantMessage, CallId, Message, MessageError, MessageErrorKind, MessageId, MessageWithParts,
    Part, PartBody, PartId, SessionId, ToolState, Usage, UserMessage,
};

use super::fold_draft::{Draft, DraftMessage, DraftPart, DraftTool};
use super::transcript_fold::{session_id, shaped};

pub(super) fn build(context: &str, draft: Draft) -> Vec<MessageWithParts> {
    let Some(session) = session_id(context) else {
        return Vec::new();
    };
    let agent = draft.agent.clone();
    let mut parent: Option<MessageId> = None;
    draft
        .messages
        .into_iter()
        .enumerate()
        .filter_map(|(seq, message)| {
            let source = format!("{context}/{}", message.key);
            let id =
                MessageId::parse(&shaped(MessageId::PREFIX, message.at_ms, seq, &source)).ok()?;
            let parts = parts(&session, &id, &source, &message);
            let header = if message.user {
                parent = Some(id.clone());
                Message::User(UserMessage {
                    id,
                    session_id: session.clone(),
                    agent: agent.clone(),
                    model: String::new(),
                    system: false,
                    created_at: message.at_ms,
                })
            } else {
                Message::Assistant(reply(&session, id, parent.clone(), &agent, &message))
            };
            Some(MessageWithParts {
                message: header,
                parts,
            })
        })
        .collect()
}

fn reply(
    session: &SessionId,
    id: MessageId,
    parent: Option<MessageId>,
    agent: &str,
    message: &DraftMessage,
) -> AssistantMessage {
    AssistantMessage {
        parent_id: parent.unwrap_or_else(|| id.clone()),
        id,
        session_id: session.clone(),
        agent: agent.to_owned(),
        model: String::new(),
        system: false,
        error: message.error.as_ref().map(|cause| MessageError {
            kind: MessageErrorKind::Unknown,
            message: cause.clone(),
            status: None,
            retryable: false,
        }),
        usage: Usage::default(),
        finish: None,
        created_at: message.at_ms,
        completed_at: message.done_ms,
    }
}

fn parts(
    session: &SessionId,
    message: &MessageId,
    source: &str,
    draft: &DraftMessage,
) -> Vec<Part> {
    draft
        .parts
        .iter()
        .enumerate()
        .filter_map(|(seq, part)| {
            let at = part.at_ms(draft.at_ms);
            let id =
                PartId::parse(&shaped(PartId::PREFIX, at, seq, &format!("{source}#{seq}"))).ok()?;
            let body = match part {
                DraftPart::Text(text) => PartBody::Text {
                    text: text.clone(),
                    synthetic: false,
                },
                DraftPart::Reasoning(text) => PartBody::Reasoning {
                    text: text.clone(),
                    provider_data: None,
                },
                DraftPart::File { name, mime } => PartBody::File {
                    mime: mime.clone(),
                    name: Some(name.clone()),
                    url: String::new(),
                },
                DraftPart::Tool(tool) => PartBody::Tool {
                    call_id: CallId::try_new(tool.id.clone()).ok()?,
                    tool: tool.name.clone(),
                    state: Box::new(tool_state(tool, at)),
                },
            };
            Some(Part {
                id,
                session_id: session.clone(),
                message_id: message.clone(),
                created_at: at,
                updated_at: at,
                body,
            })
        })
        .collect()
}

fn tool_state(tool: &DraftTool, started: i64) -> ToolState {
    let input = tool.arguments.clone().into();
    match (&tool.output, tool.finished) {
        (Some(output), _) => ToolState::Completed {
            input,
            output: output.clone(),
            title: tool.name.clone(),
            metadata: Default::default(),
            attachments: Vec::new(),
            started,
            ended: tool.ended_ms.unwrap_or(started),
        },
        (None, true) => ToolState::Completed {
            input,
            output: String::new(),
            title: tool.name.clone(),
            metadata: Default::default(),
            attachments: Vec::new(),
            started,
            ended: tool.ended_ms.unwrap_or(started),
        },
        (None, false) if tool.held => ToolState::Pending { input },
        (None, false) => ToolState::Running {
            input,
            title: None,
            metadata: Default::default(),
            started,
        },
    }
}
