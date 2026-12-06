//! The shell's extras: the welcome over a new session and the projects in
//! the sidebar, in the order the person chose.
//!
//! The host keeps one [`ShellExtras`] and implements [`ExtrasHost`]; the
//! sidebar's head draws the search field over the project list
//! ([`sidebar_head`]) and the empty session draws the welcome
//! ([`welcome`]) over its composer.

mod hero;
mod live;
mod projects;
#[cfg(test)]
mod tests;

use systemprompt_identifiers::engine::ProjectId;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::projects::project_list;

pub use hero::{HeroShowing, hero_intent, named, random_unit, typing_now, welcome};
pub use live::{follow_hero, follow_projects, palette_entries, run_palette, shell_key};
pub use projects::{ProjectMove, ProjectShelf, project_host, projects_of};

/// The extras' state: the welcome's showing and the sidebar's projects.
#[derive(Debug, Default)]
pub struct ShellExtras {
    pub hero: HeroShowing,
    pub projects: ProjectShelf,
}

/// What the extras ask of the window that holds them.
pub trait ExtrasHost {
    fn extras(&mut self) -> &mut ShellExtras;
    fn focus_composer(&mut self);
    fn open_project(&mut self, project: &ProjectId);
    fn save_order(&mut self, change: &ProjectMove);
    // Why: the platform's folder picker, whose folder becomes a project.
    fn add_project(&mut self);
    // Why: the sessions the projects come from, read again.
    fn retry_projects(&mut self);
}

// Why: the project list sits between the search field and the session
// list, so it joins the sidebar under the search field it is handed.
#[must_use]
pub fn sidebar_head<S: ExtrasHost + 'static>(
    t: &'static Tokens,
    extras: &ShellExtras,
    search: El,
    size: SizeClass,
    layer: &mut Vec<El>,
) -> El {
    let list = project_list(t, &extras.projects.order, size, project_host::<S>(), layer);
    col()
        .key("sidebar-head")
        .w_full()
        .gap(t.layout.space.sm)
        .child(search)
        .child(list)
}
