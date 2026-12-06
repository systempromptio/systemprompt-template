//! What the host holds for the composer: the draft, the files to send with
//! it, where sending stands, the model it goes to, whether the model picker
//! is open (the model chip is then marked expanded) and the session's
//! token total when the model reports one.

use std::collections::BTreeMap;
use systemprompt_models::session::run::{AttachmentInput, EffortLevel};
use systemprompt_ui_screens::composer::Submission;

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use super::held::{AttachmentDetail, Refusal};
use super::send_motion::SendMotion;

/// Where the last send stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SendPhase {
    #[default]
    Idle,
    Sending,
    Streaming,
    Failed {
        cause: String,
    },
    Stopping,
    // Why: The person stopped the last reply; what it wrote so far is kept.
    Stopped,
}

/// The composer's state. The draft stays when a send fails, so nothing the
/// person wrote is lost.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposerState {
    pub draft: TextEdit,
    pub attachments: Vec<AttachmentInput>,
    // Why: each attachment's kind and size by its name, once the host has
    // read them, and the files it could not take, which are never sent.
    pub details: BTreeMap<String, AttachmentDetail>,
    pub refused: Vec<Refusal>,
    pub phase: SendPhase,
    pub model: Option<String>,
    pub tokens: Option<u64>,
    pub picking_model: bool,
    // Why: the effort levels the chosen model offers (empty hides the effort
    // chip), the one chosen for this draft (`None` the model's default) and
    // whether the levels are open under the chip.
    pub efforts: Vec<EffortLevel>,
    pub effort: Option<EffortLevel>,
    pub picking_effort: bool,
    pub locale: Locale,
    // Why: the send motion's stamp and the host clock it was last drawn at
    // (send_motion).
    pub motion: Option<SendMotion>,
    pub clock: f64,
}

impl ComposerState {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.draft.text.trim().is_empty() && self.attachments.is_empty()
    }

    #[must_use]
    pub const fn is_streaming(&self) -> bool {
        matches!(self.phase, SendPhase::Streaming)
    }

    #[must_use]
    pub fn can_send(&self) -> bool {
        !self.is_empty() && !matches!(self.phase, SendPhase::Sending)
    }

    // Why: the submission core's composer model classifies and routes; the
    // draft is cleared only once the host says the send was accepted.
    #[must_use]
    pub fn submission(&self, delivery: systemprompt_models::session::run::Delivery) -> Submission {
        Submission {
            text: self.draft.text.clone(),
            attachments: self.attachments.clone(),
            delivery,
            form: None,
        }
    }

    pub fn accepted(&mut self) {
        self.draft = TextEdit::default();
        self.attachments.clear();
        self.details.clear();
        self.refused.clear();
        self.phase = SendPhase::Streaming;
    }

    pub fn failed(&mut self, cause: impl Into<String>) {
        self.phase = SendPhase::Failed {
            cause: cause.into(),
        };
    }
}

// Why: an unnamed paste's key; its chip says it in the reader's words.
const PASTED_KEY: &str = "pasted-file";

// Why: the key an attachment keeps, its file name; an unnamed paste's chip
// shows its own words over this key.
#[must_use]
pub fn attachment_name(input: &AttachmentInput) -> String {
    match input {
        AttachmentInput::Path(path) => path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        ),
        AttachmentInput::DataUrl { name, .. } => {
            name.clone().unwrap_or_else(|| PASTED_KEY.to_owned())
        },
    }
}
