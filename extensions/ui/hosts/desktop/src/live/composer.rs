//! The composer's work beyond a plain send:
//!
//! the "/" and "@" lists it opens on the draft field and what a choice writes
//! into the draft, the last message recalled for editing, the attachments each
//! session's draft keeps while another is open, and the send itself, which runs
//! a known slash command through the engine's command path and anything else as
//! a prompt with its attachments.
//!
//! The last message comes back as a new draft: the engine can revert a
//! session to before a message, which would drop every later message, so
//! recalling it never revises the one already sent.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

use systemprompt_engine::run::{CommandInput, PromptInput};
use systemprompt_engine::store::SessionId;
use systemprompt_harness::client::screen::composer::{CommandCall, Intent, Submission, classify};
use systemprompt_models::session::Message;
use systemprompt_models::session::run::{AttachmentInput, CommandInfo, EffortLevel};
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{
    AttachmentDetail, INPUT_KEY, Refusal, Trigger, attachment_name, trigger, with_command,
    with_mention,
};
use systemprompt_ui_views::pickers::PickerKind;

use super::attachments::ComposerEffect;
use super::effect::Outgoing;
use super::error::LiveError;
use super::services::Services;
use super::{Effect, LiveApp, clipboard};

// Why: a draft's attachments wait here while another session is open, so
// switching back finds them as they were left.
#[derive(Debug, Clone, Default)]
struct Parked {
    attachments: Vec<AttachmentInput>,
    details: BTreeMap<String, AttachmentDetail>,
    refused: Vec<Refusal>,
}

/// The composer's lists and files beside its state: the list the composer
/// opened (`None` while that list is read), whether files are dragged over
/// the window, and each waiting draft's attachments.
#[derive(Debug, Default)]
pub struct Composing {
    pub suggesting: Option<PickerKind>,
    pub commands: Option<Result<Vec<CommandInfo>, LiveError>>,
    pub files: Option<Result<Vec<PathBuf>, LiveError>>,
    pub dragging: bool,
    parked: HashMap<Option<SessionId>, Parked>,
    pub(super) efforts: super::effort::Efforts,
}

impl LiveApp {
    // Why: the folder a send goes to: the open session's, else the project.
    #[must_use]
    pub fn work_directory(&self) -> Option<PathBuf> {
        self.open
            .as_ref()
            .and_then(|o| o.session.as_ref())
            .map(|s| s.directory.clone())
            .or_else(|| self.project.clone())
    }

    // Why: the list hangs from the draft field, starting from what was typed
    // after the trigger, and is read again each time it opens.
    pub(super) fn open_suggestions(&mut self, kind: PickerKind) {
        let query = match (kind, trigger(&self.composer.draft.text)) {
            (PickerKind::Command, Some(Trigger::Command(query)))
            | (PickerKind::File, Some(Trigger::Mention(query))) => query,
            _ => String::new(),
        };
        self.composing.suggesting = Some(kind);
        self.picker.open(kind, INPUT_KEY);
        self.picker.set_query(query);
        self.reread_suggestions();
    }

    pub(super) fn reread_suggestions(&mut self) {
        let Some(kind) = self.composing.suggesting else {
            return;
        };
        let Some(dir) = self.work_directory() else {
            match kind {
                PickerKind::Command => self.composing.commands = Some(Err(LiveError::NoProject)),
                _ => self.composing.files = Some(Err(LiveError::NoProject)),
            }
            return;
        };
        let effect = if kind == PickerKind::Command {
            self.composing.commands = None;
            ComposerEffect::Commands(dir)
        } else {
            self.composing.files = None;
            ComposerEffect::Files(dir)
        };
        self.push(Effect::Composer(effect));
    }

    // Why: a choice names an item of the list the composer opened; any
    // other is the model or project picker's.
    #[must_use]
    pub fn suggests(&self, id: &str) -> bool {
        match self.composing.suggesting {
            Some(PickerKind::Command) => matches!(
                &self.composing.commands,
                Some(Ok(list)) if list.iter().any(|c| c.name == id)
            ),
            Some(PickerKind::File) => matches!(
                &self.composing.files,
                Some(Ok(list)) if list.iter().any(|p| p.display().to_string() == id)
            ),
            _ => false,
        }
    }

    pub(super) fn chose_suggestion(&mut self, id: &str) {
        match self.composing.suggesting.take() {
            Some(PickerKind::Command) => self.use_command(id),
            Some(PickerKind::File) => self.use_mention(id),
            _ => {},
        }
    }

    // Why: the command leads the draft; text already written that was not
    // the command being typed stays after it as its arguments.
    pub(super) fn use_command(&mut self, name: &str) {
        let text = &self.composer.draft.text;
        let kept = match trigger(text) {
            Some(Trigger::Command(_)) => String::new(),
            _ => text.trim().to_owned(),
        };
        self.composer.draft = TextEdit::new(format!("{}{kept}", with_command(name)));
    }

    // Why: the engine reads a file it is given as an attachment, by its path
    // under the session's folder; the draft names it after "@".
    pub(super) fn use_mention(&mut self, path: &str) {
        self.composer.draft = TextEdit::new(with_mention(&self.composer.draft.text, path));
        if let Some(dir) = self.work_directory() {
            self.push(Effect::Composer(ComposerEffect::Check(vec![
                dir.join(path),
            ])));
        }
    }

    // Why: Up on an empty draft brings back the last message the person
    // sent in this session, its own words, as a new draft.
    pub(super) fn edit_last(&mut self) {
        if !self.composer.draft.text.is_empty() {
            return;
        }
        let last = self.open.as_ref().and_then(|open| {
            open.visible()
                .iter()
                .rev()
                .find(|m| matches!(m.message, Message::User(_)))
                .map(|m| m.message.id().as_str().to_owned())
        });
        if let Some(text) = last.and_then(|id| clipboard::message_text(self, &id)) {
            self.composer.draft = TextEdit::new(text);
        }
    }

    pub(super) fn remove_attachment(&mut self, name: &str) {
        let composer = &mut self.composer;
        composer.attachments.retain(|a| attachment_name(a) != name);
        composer.details.remove(name);
        composer.refused.retain(|r| r.name != name);
    }

    // Why: called with the draft's text, before the open session changes.
    pub(super) fn park_attachments(&mut self) {
        let id = self.current().cloned();
        let parked = Parked {
            attachments: std::mem::take(&mut self.composer.attachments),
            details: std::mem::take(&mut self.composer.details),
            refused: std::mem::take(&mut self.composer.refused),
        };
        if parked.attachments.is_empty() && parked.refused.is_empty() {
            self.composing.parked.remove(&id);
        } else {
            self.composing.parked.insert(id, parked);
        }
    }

    pub(super) fn unpark_attachments(&mut self) {
        let id = self.current().cloned();
        let parked = self.composing.parked.remove(&id).unwrap_or_default();
        self.composer.attachments = parked.attachments;
        self.composer.details = parked.details;
        self.composer.refused = parked.refused;
    }
}

// Why: a prompt goes to the chosen model at the draft's effort level, `None`
// leaving the model's default.
pub(super) fn prompt_input(
    id: SessionId,
    directory: PathBuf,
    submission: Submission,
    (model, effort): (Option<String>, Option<EffortLevel>),
) -> PromptInput {
    PromptInput {
        session_id: id,
        directory,
        text: submission.text,
        attachments: submission.attachments,
        agent: None,
        model,
        effort,
        delivery: submission.delivery,
        form: submission.form,
    }
}

// Why: a draft that names a command the engine offers for the folder runs
// it (with no attachments, as the harness classifies it); anything else is
// a prompt with its attachments.
pub async fn deliver(
    s: &Services,
    id: SessionId,
    directory: PathBuf,
    outgoing: Outgoing,
) -> Result<(), LiveError> {
    let Outgoing {
        submission,
        model,
        effort,
    } = outgoing;
    let commands = if submission.text.trim_start().starts_with('/') {
        s.engine.commands(&directory).await?
    } else {
        Vec::new()
    };
    let sent = match classify(submission, &commands) {
        Intent::Command(CommandCall {
            name,
            arguments,
            delivery,
        }) => s
            .engine
            .command(CommandInput {
                session_id: id,
                directory,
                name,
                arguments,
                agent: None,
                model,
                delivery,
            })
            .await
            .map(drop),
        Intent::Prompt(submission) => s
            .engine
            .prompt(prompt_input(id, directory, submission, (model, effort)))
            .await
            .map(drop),
    };
    sent.map_err(LiveError::from)
}
