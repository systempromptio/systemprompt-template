//! What the credentials pane reads: the credentials a person holds for
//! routines (listed by name and kind, never by value), the routines one can
//! be granted to, and where the pane stands.

use std::fmt;

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

use crate::transcript::RowRef;

/// The kind of secret a credential holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CredentialKind {
    #[default]
    GitToken,
    McpToken,
    McpUrl,
    Generic,
}

impl CredentialKind {
    pub const ALL: [Self; 4] = [Self::GitToken, Self::McpToken, Self::McpUrl, Self::Generic];
}

/// Whether a credential still works: ready, past its expiry, or gone from the
/// store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CredentialHealth {
    #[default]
    Ready,
    Expired,
    Missing,
}

/// One credential the person holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldCredential {
    pub id: RowRef,
    pub name: String,
    pub kind: CredentialKind,
    pub health: CredentialHealth,
    pub managed: bool,
    pub used_by: Vec<String>,
}

/// A routine a credential can be granted to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantTarget {
    pub id: RowRef,
    pub name: String,
}

/// Where the pane's read stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CredentialsLoad {
    #[default]
    Loading,
    Ready,
    Offline,
    Refused {
        reason: String,
    },
    Failed {
        cause: String,
    },
}

/// The question the pane is asking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialsAsk {
    Replace(RowRef),
    Revoke(RowRef),
    Grant(RowRef),
}

/// A secret on its way to the store: never printed, never kept.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretValue(String);

impl SecretValue {
    #[must_use]
    pub const fn new(value: String) -> Self {
        Self(value)
    }

    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SecretValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretValue(..)")
    }
}

/// The credentials pane: the list, the add form and the question asked.
#[derive(Debug, Clone, Default)]
pub struct CredentialsPane {
    pub locale: Locale,
    pub load: CredentialsLoad,
    pub items: Vec<HeldCredential>,
    pub routines: Vec<GrantTarget>,
    pub adding: bool,
    pub kind: CredentialKind,
    pub label: TextEdit,
    pub secret: TextEdit,
    pub attempted: bool,
    pub saving: bool,
    pub fault: Option<String>,
    pub ask: Option<CredentialsAsk>,
}

impl CredentialsPane {
    #[must_use]
    pub fn find(&self, id: &RowRef) -> Option<&HeldCredential> {
        self.items.iter().find(|c| &c.id == id)
    }
}
