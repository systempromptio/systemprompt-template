//! The gallery's record for the `DynWork` port's stories: the state each
//! piece's handlers are bound to.

use systemprompt_ui_components::anchored_popover::AnchoredState;
use systemprompt_ui_components::date_time::DateTimeState;
use systemprompt_ui_components::drag_list::DragState;
use systemprompt_ui_components::drawer_tabs::{DrawerTabsHost, DrawerTabsState};
use systemprompt_ui_components::mention_field::MentionState;
use systemprompt_ui_components::theme::rune::TextEdit;
use systemprompt_ui_components::zone_picker::ZoneState;

use crate::story::Gallery;

/// What the port's pieces lend their handlers: one record per piece, so a
/// story's view and the gallery's state agree on the types they bind.
pub struct Port {
    pub mention: MentionState,
    pub when: DateTimeState,
    pub names: Vec<TextEdit>,
    pub values: Vec<TextEdit>,
    pub zone: ZoneState,
    pub popover: AnchoredState,
    pub note: TextEdit,
    pub drag: DragState,
    pub drawer: DrawerTabsState,
    pub grid_width: f32,
}

impl std::fmt::Debug for Port {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Port").finish_non_exhaustive()
    }
}

impl Default for Port {
    fn default() -> Self {
        let edits = |list: &[&str]| list.iter().map(|s| TextEdit::new(*s)).collect();
        Self {
            mention: MentionState::default(),
            when: DateTimeState {
                zone: "UTC".to_owned(),
                ..DateTimeState::default()
            },
            names: edits(&["API_KEY", "REGION", "API_KEY"]),
            values: edits(&["sk-live", "eu-west-1", "sk-test"]),
            zone: ZoneState::default(),
            popover: AnchoredState::default(),
            note: TextEdit::default(),
            drag: DragState::default(),
            drawer: DrawerTabsState::new(320.0, 320.0, 720.0),
            grid_width: 0.0,
        }
    }
}

impl DrawerTabsHost for Gallery {
    fn drawer_tabs(&mut self) -> &mut DrawerTabsState {
        &mut self.port.drawer
    }
}
