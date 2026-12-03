//! What this person may do with a document.
//!
//! Read from the access the open document or the listing states for them; a
//! document offers only the actions it allows.

use std::str::FromStr as _;

use systemprompt_drive::view::DocumentItem;
use systemprompt_models::documents::{AccessLevel, DocumentAction};

/// An action on a document the Drive offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DriveAbility {
    Open,
    Copy,
    Comment,
    Reply,
    Resolve,
    Rename,
    Move,
    Restore,
    Share,
    Trash,
    Transfer,
}

impl DriveAbility {
    pub const ALL: [Self; 11] = [
        Self::Open,
        Self::Copy,
        Self::Comment,
        Self::Reply,
        Self::Resolve,
        Self::Rename,
        Self::Move,
        Self::Restore,
        Self::Share,
        Self::Trash,
        Self::Transfer,
    ];

    // Why: the instance's own rule for what each action needs, so the window
    // offers no action the instance would refuse.
    #[must_use]
    pub const fn needs(self) -> AccessLevel {
        let action = match self {
            Self::Open | Self::Copy => DocumentAction::View,
            Self::Comment | Self::Reply | Self::Resolve => DocumentAction::Comment,
            Self::Rename | Self::Move | Self::Restore => DocumentAction::Edit,
            Self::Share => DocumentAction::Share,
            Self::Trash => DocumentAction::Delete,
            Self::Transfer => DocumentAction::Own,
        };
        action.required_level()
    }
}

/// The access this person holds on one document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DriveAbilities {
    pub level: Option<AccessLevel>,
}

// Why: older instances state the access as a role name; each is read as the
// level it grants.
fn role(raw: &str) -> Option<AccessLevel> {
    match raw {
        "owner" => Some(AccessLevel::Own),
        "editor" | "writer" => Some(AccessLevel::Edit),
        "commenter" => Some(AccessLevel::Comment),
        "viewer" | "reader" => Some(AccessLevel::View),
        _ => None,
    }
}

impl DriveAbilities {
    #[must_use]
    pub fn of(item: &DocumentItem) -> Self {
        item.my_access
            .as_deref()
            .map_or_else(Self::default, Self::stated)
    }

    #[must_use]
    pub fn stated(raw: &str) -> Self {
        Self {
            level: AccessLevel::from_str(raw).ok().or_else(|| role(raw)),
        }
    }

    // Why: a document listed with no stated access was listed to this person,
    // so it can be opened and copied and nothing more.
    #[must_use]
    pub fn allows(self, ability: DriveAbility) -> bool {
        self.level.unwrap_or(AccessLevel::View) >= ability.needs()
    }

    #[must_use]
    pub fn offered(self) -> Vec<DriveAbility> {
        DriveAbility::ALL
            .into_iter()
            .filter(|a| self.allows(*a))
            .collect()
    }
}
