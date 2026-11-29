//! The composer's decisions that need no window.
//!
//! What a key press does, what a submit sends, when the completion list opens
//! and what choosing an entry writes, whether send is ready and which hint the
//! toolbar shows. The view reads the input and settings and applies these.

use systemprompt_engine::run::CommandInfo;

use crate::app::settings::DeliveryPref;
use crate::composer::drafts::Attachment;
use crate::composer::input::delivery;
use crate::composer::popup::{self, Popup, PopupKind, Trigger};
use systemprompt_harness::client::screen::composer::Submission;

pub const fn enter(enter_sends: bool, secondary: bool, shift: bool) -> Option<bool> {
    match (shift, enter_sends, secondary) {
        (true, _, _) | (false, false, false) => None,
        (false, true, alternate) => Some(alternate),
        (false, false, true) => Some(false),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscapeAction {
    ClosePopup,
    Stop,
    Pass,
}

pub const fn escape(popup_open: bool, busy: bool) -> EscapeAction {
    if popup_open {
        EscapeAction::ClosePopup
    } else if busy {
        EscapeAction::Stop
    } else {
        EscapeAction::Pass
    }
}

pub fn submission(
    text: &str,
    attachments: &[Attachment],
    preference: DeliveryPref,
    alternate: bool,
) -> Option<Submission> {
    let submission = Submission {
        text: text.trim_end().to_owned(),
        attachments: attachments
            .iter()
            .map(|attachment| attachment.input.clone())
            .collect(),
        delivery: delivery(preference, alternate),
    };
    (!submission.is_empty()).then_some(submission)
}

pub fn ready(has_model: bool, text: &str, attachments: &[Attachment]) -> bool {
    has_model && (!text.trim().is_empty() || !attachments.is_empty())
}

pub fn open_popup(
    text: &str,
    cursor: usize,
    commands: &[CommandInfo],
    files: &[String],
) -> Option<Popup> {
    match popup::trigger(text, cursor)? {
        Trigger::Slash { query } => Some(Popup {
            kind: PopupKind::Slash,
            items: popup::command_items(&query, commands),
            selected: 0,
        }),
        Trigger::Mention { start, query } => Some(Popup {
            kind: PopupKind::Mention { start },
            items: popup::path_items(&query, files),
            selected: 0,
        }),
    }
}

pub fn popup_has_items(popup: Option<&Popup>) -> bool {
    popup.is_some_and(|popup| !popup.items.is_empty())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Accepted {
    Command(String),
    Mention {
        text: String,
        caret: usize,
        attachment: Attachment,
    },
}

pub fn accept(popup: &Popup, index: Option<usize>, text: &str, cursor: usize) -> Option<Accepted> {
    let item = index.map_or_else(|| popup.current(), |index| popup.items.get(index))?;
    Some(match popup.kind {
        PopupKind::Slash => Accepted::Command(format!("/{} ", item.value)),
        PopupKind::Mention { start } => {
            let (text, caret) = popup::insert_mention(text, start, cursor, &item.value);
            Accepted::Mention {
                text,
                caret,
                attachment: Attachment::mention(&item.value),
            }
        },
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    Idle,
    IdleCtrl,
    Steer,
    Queue,
}

pub const fn hint(busy: bool, enter_sends: bool, preference: DeliveryPref) -> Hint {
    match (busy, enter_sends, preference) {
        (false, true, _) => Hint::Idle,
        (false, false, _) => Hint::IdleCtrl,
        (true, _, DeliveryPref::Steer) => Hint::Steer,
        (true, _, DeliveryPref::Queue) => Hint::Queue,
    }
}
