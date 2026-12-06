//! What the panel offers before anything is sent.
//!
//! An address typed in the invite field that names no one the instance knows,
//! offered as an invitation from outside; and the rules a public link keeps,
//! its days and its optional password, the same the instance enforces.

use systemprompt_ui_components::mention_field::MentionState;

use super::mail::plain_address;

pub const INVITE_DAYS: u32 = 30;
pub const LINK_DAYS: u32 = 30;
const PASSWORD_CHARS: usize = 8;
const PASSWORD_BYTES: usize = 72;

/// Which rule a public link asked for breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkRule {
    Days,
    Password,
}

/// A public link that keeps the rules: its days, and its password if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkDraft {
    pub password: Option<String>,
    pub days: u32,
}

/// The link the instance takes: `days` from 1 to 30, 30 when none is
/// asked; a password trimmed to nothing is none, else 8 characters to 72
/// bytes.
///
/// # Errors
///
/// The rule the asked link breaks.
pub fn link_draft(password: &str, days: Option<i64>) -> Result<LinkDraft, LinkRule> {
    let days = match days {
        None => LINK_DAYS,
        Some(d) => u32::try_from(d)
            .ok()
            .filter(|d| (1..=LINK_DAYS).contains(d))
            .ok_or(LinkRule::Days)?,
    };
    let password = if password.trim().is_empty() {
        None
    } else if password.chars().count() < PASSWORD_CHARS || password.len() > PASSWORD_BYTES {
        return Err(LinkRule::Password);
    } else {
        Some(password.to_owned())
    };
    Ok(LinkDraft { password, days })
}

/// The address typed in the invite field when it names no one yet and is
/// one plain email, lower-cased as the instance keeps it.
#[must_use]
pub fn outside_email(invite: &MentionState) -> Option<String> {
    if invite.edit.pills().next().is_some() {
        return None;
    }
    let typed = invite.edit.text.trim();
    plain_address(typed).then(|| typed.to_lowercase())
}
