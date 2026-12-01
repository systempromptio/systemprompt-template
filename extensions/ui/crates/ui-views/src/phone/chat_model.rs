//! The Chat destination's reading of the library's conversation: where
//! sending stands, the transcript's rows, held calls and load, what the
//! composer shows beside the draft, and the agents page.

use std::collections::BTreeSet;

use systemprompt_mobile::{
    AttachmentProgress, ChatSendFault, ConversationSnapshot, FeaturePhase, Limit, StreamPhase,
};

use super::approvals::{self, Decision};
use super::chat::{Opening, cause};
use super::phase::{page_load, transcript_load};
use super::transcript_fold::{conversation, ms};
use super::{Dictation, DictationStop, PhoneShell};
use crate::composer::{ComposerExtras, Dictating, SendPhase, Upload, UploadPhase};
use crate::runs::{AgentChoice, AgentsModel};
use crate::transcript::{ApprovalPhase, Load, Source, TranscriptRows};

const EMPTY: &str = "Write a message first.";
const UPLOADING: &str = "Wait for the attachments to finish uploading.";
const REFUSED_FILES: &str = "Remove the refused attachments first.";
const AFTER_START: &str = "Files can be attached only before the first message.";
const ATTACHMENTS_OFF: &str = "This instance does not take attachments.";
const NO_MIC: &str = "Dictation is not available on this phone.";
const NO_MIC_PERMISSION: &str = "Allow the microphone in the system's settings to dictate.";
const NOTHING_HEARD: &str = "Nothing was heard.";

#[must_use]
pub fn composer_phase(snapshot: &ConversationSnapshot) -> SendPhase {
    if snapshot.stopping {
        return SendPhase::Stopping;
    }
    if snapshot.sending {
        return SendPhase::Sending;
    }
    if let Some(fault) = &snapshot.send_fault {
        let words = match fault {
            ChatSendFault::Empty => EMPTY,
            ChatSendFault::AttachmentsUploading => UPLOADING,
            ChatSendFault::AttachmentsRefused => REFUSED_FILES,
            ChatSendFault::AttachmentsAfterStart => AFTER_START,
            ChatSendFault::Refused { fault } => cause(fault),
        };
        return SendPhase::Failed {
            cause: words.to_owned(),
        };
    }
    let replying = snapshot.messages.last().is_some_and(|m| !m.complete)
        || snapshot.tools.iter().any(|tool| !tool.finished);
    let live = matches!(
        snapshot.stream,
        StreamPhase::Connecting | StreamPhase::Live | StreamPhase::Reconnecting { .. }
    );
    if snapshot.stopped {
        SendPhase::Stopped
    } else if live && replying {
        SendPhase::Streaming
    } else {
        SendPhase::Idle
    }
}

fn decided(sent: &Decision) -> ApprovalPhase {
    match sent {
        Decision::Allow => ApprovalPhase::Approving,
        Decision::AllowForSession => ApprovalPhase::ApprovingAlways,
        Decision::Deny { feedback } => ApprovalPhase::Denying {
            feedback: feedback.clone(),
        },
    }
}

/// Folds the held conversation into the transcript again: its rows (the
/// unseen count kept), its held calls as waiting lines (each request is
/// answered on its own page of the Approvals destination), and where its
/// read and its stream stand.
pub fn refold(shell: &mut PhoneShell) {
    let slot = approvals::slot(shell);
    let phase_of = |call: &str| -> ApprovalPhase {
        let Some(slot) = slot else {
            return ApprovalPhase::Asking;
        };
        if slot.confirming.as_deref() == Some(call) {
            return ApprovalPhase::Widening;
        }
        slot.sent.get(call).map_or(ApprovalPhase::Asking, decided)
    };
    let chat = &shell.chat;
    let now = chat.at.unwrap_or(std::time::UNIX_EPOCH);
    let folded = chat
        .snapshot
        .as_ref()
        .map(|snapshot| conversation(snapshot, phase_of, now));
    let read = chat.snapshot.as_ref().map(|s| (&s.phase, &s.stream));
    let load = stream_load(&chat.opening, read, now);
    let (messages, pending) = folded.unwrap_or_default();
    let held: BTreeSet<String> = pending.into_iter().map(|a| a.call).collect();
    let rows = TranscriptRows::build(Source {
        messages: &messages,
        records: &[],
        held: &held,
        now_ms: ms(now),
        earlier: 0,
    });
    let transcript = &mut shell.chat.transcript;
    transcript.set_rows(rows);
    transcript.set_held(held);
    transcript.load = load;
}

/// Where a session's transcript stands: a conversation or run that did not
/// open, its read, or its stream when that is not live.
pub(super) fn stream_load(
    opening: &Opening,
    read: Option<(&FeaturePhase, &StreamPhase)>,
    now: std::time::SystemTime,
) -> Load {
    match (opening, read) {
        (Opening::Failed { cause }, _) => Load::Failed {
            cause: cause.clone(),
        },
        (Opening::Refused { cause }, _) => Load::Refused {
            cause: cause.clone(),
        },
        (_, None) => Load::Loading,
        (_, Some((phase, stream))) => match stream {
            StreamPhase::Reconnecting { attempt } => Load::Reconnecting { attempt: *attempt },
            StreamPhase::Paused => Load::Paused,
            StreamPhase::Failed { fault } => Load::Interrupted {
                cause: cause(fault).to_owned(),
            },
            StreamPhase::Idle
            | StreamPhase::Connecting
            | StreamPhase::Live
            | StreamPhase::Finished => transcript_load(phase, now, cause),
        },
    }
}

fn limit(limit: &Limit) -> String {
    match limit {
        Limit::AttachmentsDisabled => ATTACHMENTS_OFF.to_owned(),
        Limit::Attachment { mime, size } => {
            format!(
                "Too large or not allowed here: {mime}, {} KB",
                size.div_ceil(1024)
            )
        },
        Limit::Instance { .. } => cause(&systemprompt_mobile::FeatureFault::Limit {
            limit: limit.clone(),
        })
        .to_owned(),
    }
}

/// What the composer shows beside the draft: each attachment's upload,
/// dictation, the mic, the agent chip before the first message, and a stop
/// or retry that did nothing.
#[must_use]
pub fn extras(shell: &PhoneShell) -> ComposerExtras {
    let snapshot = shell.chat.snapshot.as_ref();
    let uploads = snapshot
        .map(|s| {
            s.composer
                .attachments
                .iter()
                .map(|file| Upload {
                    name: file.spec.name.clone(),
                    phase: match &file.progress {
                        AttachmentProgress::Opening => UploadPhase::Opening,
                        AttachmentProgress::Uploading {
                            sent_bytes,
                            total_bytes,
                            ..
                        } => UploadPhase::Uploading {
                            sent: *sent_bytes,
                            total: *total_bytes,
                        },
                        AttachmentProgress::Uploaded { .. } => UploadPhase::Uploaded,
                        AttachmentProgress::Refused { limit: l } => {
                            UploadPhase::Refused { cause: limit(l) }
                        },
                        AttachmentProgress::Failed { fault } => UploadPhase::Failed {
                            cause: cause(fault).to_owned(),
                        },
                    },
                })
                .collect()
        })
        .unwrap_or_default();
    let dictation = shell.platform.dictation.as_ref().and_then(|d| match d {
        Dictation::Listening { heard } => Some(Dictating::Listening {
            heard: heard.clone(),
        }),
        Dictation::Heard { .. } => None,
        Dictation::Stopped { reason } => Some(Dictating::Stopped {
            cause: match reason {
                DictationStop::NothingHeard => NOTHING_HEARD,
                DictationStop::NotAvailable => NO_MIC,
                DictationStop::NoPermission => NO_MIC_PERMISSION,
            }
            .to_owned(),
        }),
    });
    ComposerExtras {
        uploads,
        dictation,
        mic: true,
        model_chip: matches!(shell.chat.held, Some(super::chat::Held::New { .. }))
            && shell.chat.sent == 0,
        control_fault: snapshot
            .and_then(|s| s.control_fault.as_ref())
            .map(|fault| cause(fault).to_owned()),
        dropping: false,
    }
}

/// The agents page, read from the library's directory.
#[must_use]
pub fn agents(shell: &PhoneShell) -> AgentsModel {
    let Some(directory) = shell.chat.agents.as_ref() else {
        return AgentsModel::default();
    };
    let at = shell.chat.agents_at.unwrap_or(std::time::UNIX_EPOCH);
    AgentsModel {
        load: page_load(&directory.phase, at, cause),
        agents: directory
            .agents
            .iter()
            .map(|agent| AgentChoice {
                name: agent.name.clone(),
                description: agent.description.clone(),
            })
            .collect(),
        chosen: shell.chat.chosen.clone(),
    }
}
