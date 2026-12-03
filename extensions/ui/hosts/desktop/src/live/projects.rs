//! The project switcher: the pickers' project list over the folders opened
//! lately, most recent first, with Choose folder leading to the system's folder
//! dialog.
//!
//! A folder chosen either way becomes the project and heads the recent list,
//! which the window file keeps.

use std::path::{Path, PathBuf};

use systemprompt_harness::client::screen::frame::ProjectEntry;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::pickers::{PickerItem, PickerKind, PickerList, project_items};

use super::{Effect, LiveApp, Page, links};

// Why: the control that opens the switcher and anchors the picker, which
// takes focus back when it closes: the title bar's switcher at Compact,
// Home's project line, the empty session's project chip, and on a session
// with messages, where no project control is drawn, the tab strip's app
// menu, which lists Switch project and is always in the bar (N8).
pub const SWITCHER_KEY: &str = "project-switcher";
pub const HOME_KEY: &str = "home-project";
pub const EMPTY_KEY: &str = "empty-project";
pub const APP_MENU_KEY: &str = "app-menu";
pub const CHOOSE_FOLDER: &str = "choose-folder";
const CHOOSE_FOLDER_LABEL: &str = "Choose folder";
const ACTIONS: &str = "Actions";
pub const RECENT_PROJECTS: usize = 8;

#[must_use]
pub fn folder_name(directory: &Path) -> String {
    directory.file_name().map_or_else(
        || directory.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

// Why: a folder under the person's home reads from `~`, as DynWork's tab
// preview does (`homeRelative`); any other folder keeps its whole path.
#[must_use]
pub fn home_relative(directory: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| directory.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_owned(),
        Some(rest) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        None => directory.display().to_string(),
    }
}

impl LiveApp {
    pub(super) fn open_project_switcher(&mut self) {
        let opener = if SizeClass::from_width(self.window.frame.width).is_compact() {
            SWITCHER_KEY
        } else if self.page == Page::Home {
            HOME_KEY
        } else if self.open.as_ref().is_none_or(|o| o.visible().is_empty()) {
            EMPTY_KEY
        } else {
            APP_MENU_KEY
        };
        self.picker.open(PickerKind::Project, opener);
    }

    #[must_use]
    pub fn project_list(&self) -> PickerList {
        let entries: Vec<ProjectEntry> = self
            .recent_projects
            .iter()
            .map(|directory| ProjectEntry {
                name: folder_name(directory),
                directory: directory.clone(),
            })
            .collect();
        let recent: Vec<String> = self
            .recent_projects
            .iter()
            .map(|directory| directory.display().to_string())
            .collect();
        let current = self.project.as_deref().map(folder_name);
        let mut items = project_items(&entries, current.as_deref(), &recent);
        let home = dirs::home_dir();
        for (item, entry) in items.iter_mut().zip(&entries) {
            item.hint = Some(home_relative(&entry.directory, home.as_deref()));
        }
        items.push(PickerItem::new(CHOOSE_FOLDER, CHOOSE_FOLDER_LABEL, ACTIONS));
        PickerList::Ready(items)
    }

    #[must_use]
    pub fn lists_project(&self, id: &str) -> bool {
        id == CHOOSE_FOLDER
            || self
                .recent_projects
                .iter()
                .any(|d| d.display().to_string() == id)
    }

    pub(super) fn choose_project(&mut self, id: &str) {
        if id == CHOOSE_FOLDER {
            self.push(Effect::ChooseProject);
            return;
        }
        let directory = PathBuf::from(id);
        if links::open_project(self, directory.clone()) {
            self.remember_project(directory);
        }
    }

    pub(super) fn remember_project(&mut self, directory: PathBuf) {
        self.recent_projects.retain(|known| *known != directory);
        self.recent_projects.insert(0, directory);
        self.recent_projects.truncate(RECENT_PROJECTS);
    }
}
