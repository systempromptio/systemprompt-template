//! The Members destination as the host fills it for the view.

use systemprompt_ui_components::locale::Locale;

use crate::frame::work::Place;
use crate::transcript::RowRef;

/// What a member is: a signed-in person or an anonymous visitor, shown as a
/// quiet label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MemberKind {
    #[default]
    Person,
    Anonymous,
}

/// Where the directory's read stands. Offline and denied are states of the
/// page: the first says the instance cannot be reached, the second that this
/// account may not read the directory.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum MembersLoad {
    #[default]
    Loading,
    Ready,
    Empty,
    Denied,
    Offline,
    Failed {
        cause: String,
    },
}

/// One member of the instance.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemberRow {
    pub id: RowRef,
    pub name: String,
    pub handle: String,
    pub kind: MemberKind,
    pub selected: bool,
}

/// Why the group cannot start yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupProblem {
    BadName,
    NeedsMore,
}

/// The group the selection would start: how many are chosen, and the step's
/// own state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GroupDraft {
    pub chosen: u32,
    pub busy: bool,
    pub problem: Option<GroupProblem>,
}

/// The Members destination as drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MembersModel {
    pub locale: Locale,
    pub place: Place,
    pub load: MembersLoad,
    pub members: Vec<MemberRow>,
    pub more: bool,
    pub opening: Option<RowRef>,
    pub group: GroupDraft,
    pub failed: Option<String>,
}
