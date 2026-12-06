//! The open document's layout kept with the window: which panes show and
//! how wide the index and the drawer are, written in the window file once a
//! change settles (a drag in the middle writes nothing), and read back when
//! the window opens.

use serde::{Deserialize, Serialize};
use systemprompt_ui_views::components::drawer_tabs::DrawerTabsState;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::drive::workspace::DocPanes;

use super::super::super::{Effect, LiveApp};
use super::WorkspaceUi;

// Why: the window file as it is written: a missing field reads as its
// default, so a file from before the panes were kept opens as it always did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedPanes {
    pub outline: bool,
    pub drawer: bool,
    pub marks: bool,
    pub outline_width: Option<u32>,
    pub drawer_width: Option<u32>,
}

impl Default for SavedPanes {
    fn default() -> Self {
        Self {
            outline: true,
            drawer: true,
            marks: true,
            outline_width: None,
            drawer_width: None,
        }
    }
}

impl SavedPanes {
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl WorkspaceUi {
    // Why: the layout as it stands; a drawer at its default width keeps none.
    #[must_use]
    pub fn saved(&self) -> SavedPanes {
        let default = DrawerTabsState::from_tokens(current().tokens(false));
        let width = self.drawer.pane().width();
        let moved = (width - default.pane().width()).abs() >= 0.5;
        SavedPanes {
            outline: self.panes.outline,
            drawer: self.panes.drawer,
            marks: self.panes.marks,
            outline_width: self.panes.outline_width,
            drawer_width: moved.then_some(width.round() as u32),
        }
    }

    pub fn restore(&mut self, saved: SavedPanes) {
        self.panes = DocPanes {
            outline: saved.outline,
            drawer: saved.drawer,
            marks: saved.marks,
            outline_width: saved.outline_width,
            ..self.panes
        };
        if let Some(width) = saved.drawer_width {
            self.drawer.pane_mut().set_width(width as f32);
        }
        self.kept = self.saved();
    }
}

// Why: the index follows the pointer as it moves; nothing is written until
// the drag settles.
pub(super) const fn resize(app: &mut LiveApp, width: u32) {
    let ui = &mut app.drive.ui.workspace;
    ui.panes.outline_width = Some(width);
    ui.dragging = true;
}

pub(super) const fn settle(app: &mut LiveApp) {
    app.drive.ui.workspace.dragging = false;
}

// Why: run after every change with the rest of the Drive's follow: a layout
// that differs from what was last written, and is not being dragged, is
// written to the window file once.
pub(super) fn follow(app: &mut LiveApp) {
    let ui = &mut app.drive.ui.workspace;
    if ui.dragging {
        return;
    }
    let now = ui.saved();
    if now == ui.kept {
        return;
    }
    ui.kept = now;
    let prefs = app.prefs();
    app.push(Effect::SavePrefs(prefs));
}
