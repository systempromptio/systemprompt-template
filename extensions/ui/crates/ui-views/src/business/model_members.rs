//! The Members destination as the host fills it for the view: the same
//! people and agents the Messages directory lists, in two groups.

use systemprompt_ui_components::locale::Locale;

use super::DirectoryRow;
use crate::frame::work::Place;
use crate::transcript::RowRef;

/// Where the directory's read stands.
///
/// Offline and denied are states of the page: the first says the instance
/// cannot be reached, the second that this account may not read the directory.
/// A directory that lists nobody is `Ready`: its sections each say what is
/// missing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MembersLoad {
    #[default]
    Loading,
    Ready,
    Denied,
    Offline,
    Failed {
        cause: String,
    },
}

/// The group the selection would start: how many are chosen, and the step's
/// own state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GroupDraft {
    pub chosen: u32,
    pub bad_name: bool,
}

/// The Members destination as drawn.
///
/// A row's `selected` is whether it is chosen for the group; `searching` is
/// whether the rows shown are the ones a search kept, so a section with none
/// says no one matches, not that none exist.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MembersModel {
    pub locale: Locale,
    pub place: Place,
    pub load: MembersLoad,
    pub people: Vec<DirectoryRow>,
    pub agents: Vec<DirectoryRow>,
    pub opening: Option<RowRef>,
    pub group: GroupDraft,
    pub searching: bool,
}
