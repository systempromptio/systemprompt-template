//! What the docks decide without a window.
//!
//! Which request is shown (permission
//! requests before questions, oldest first, with a count of the others), when a
//! new request starts taking keys, and what a key does to the request shown.

use std::time::Duration;

use systemprompt_engine::run::{PermissionAsk, QuestionAsk};

use crate::state::session_model::SessionModel;

pub const ARM_DELAY: Duration = Duration::from_millis(600);

/// The request at the head of the docks.
#[derive(Debug, Clone, PartialEq)]
pub enum DockHead {
    Permission(Box<PermissionAsk>),
    Question(QuestionAsk),
}

impl DockHead {
    pub const fn id(&self) -> &str {
        match self {
            Self::Permission(ask) => ask.id.as_str(),
            Self::Question(ask) => ask.id.as_str(),
        }
    }

    pub const fn kind(&self) -> HeadKind {
        match self {
            Self::Permission(_) => HeadKind::Permission,
            Self::Question(_) => HeadKind::Question,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadKind {
    Permission,
    Question,
}

/// A key that reaches the docks: the list bindings for Enter and Esc, or a
/// plain key with whether a modifier was held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockKey<'k> {
    Activate,
    Dismiss,
    Plain { key: &'k str, modified: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockAction {
    AllowOnce,
    AllowAlways,
    Reject,
    StartRejecting,
    SubmitQuestion,
    DismissQuestion,
}

pub fn head(model: &SessionModel) -> Option<(DockHead, usize)> {
    let waiting = (model.permissions.len() + model.questions.len()).saturating_sub(1);
    let first = model
        .permissions
        .first()
        .map(|ask| DockHead::Permission(Box::new(ask.clone())))
        .or_else(|| {
            model
                .questions
                .first()
                .map(|ask| DockHead::Question(ask.clone()))
        })?;
    Some((first, waiting))
}

pub fn is_armed(shown_for: Duration) -> bool {
    shown_for >= ARM_DELAY
}

pub fn dock_action(
    head: Option<HeadKind>,
    key: DockKey<'_>,
    typing: bool,
    armed: bool,
) -> Option<DockAction> {
    if typing || !armed {
        return None;
    }
    match (key, head?) {
        (DockKey::Activate, HeadKind::Permission) => Some(DockAction::AllowOnce),
        (DockKey::Activate, HeadKind::Question) => Some(DockAction::SubmitQuestion),
        (DockKey::Dismiss, HeadKind::Permission) => Some(DockAction::Reject),
        (DockKey::Dismiss, HeadKind::Question) => Some(DockAction::DismissQuestion),
        (DockKey::Plain { modified: true, .. }, _)
        | (DockKey::Plain { .. }, HeadKind::Question) => None,
        (DockKey::Plain { key, .. }, HeadKind::Permission) => match key {
            "a" => Some(DockAction::AllowAlways),
            "r" => Some(DockAction::StartRejecting),
            _ => None,
        },
    }
}
