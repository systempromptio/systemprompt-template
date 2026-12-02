//! What the live window starts from.

use std::path::PathBuf;

use systemprompt_device::accounts::AccountsSnapshot;

use super::update::UpdatePolicy;
use super::{Drafts, Prefs};

/// What the window starts from: the accounts as saved,
///
/// the project the sessions belong to (none until the person chooses a folder),
/// the saved window, the drafts left unsent and the brand's default instance
/// (none on a release channel, where the gate asks for the address) and whether
/// this build updates itself.
#[derive(Debug, Clone, Default)]
pub struct Start {
    pub accounts: AccountsSnapshot,
    pub project: Option<PathBuf>,
    pub prefs: Prefs,
    pub drafts: Drafts,
    pub default_instance: Option<String>,
    pub update: UpdatePolicy,
}
