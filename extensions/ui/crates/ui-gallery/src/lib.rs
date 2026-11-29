//! Component gallery for the native UI: one story per component per state,
//! held as data. The window lists the stories and shows one; headless,
//! `--scene <story-id>` renders one, and the tour walks every story over each
//! scheme and brand in Rune's in-process runtime and checks its element tree
//! against `expect/<story-id>.expect.json` (gate G7).

pub mod app;
pub mod error;
pub mod expect;
pub mod layout;
mod stories;
pub mod story;
pub mod tour;
pub mod tree;

pub use stories::all;
pub use story::{Gallery, SIZE, Story, View};

pub fn find(id: &str) -> Option<(usize, &'static Story)> {
    all().iter().enumerate().find(|(_, s)| s.id == id)
}
