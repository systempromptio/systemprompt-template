//! The Brain's palette commands in the window's palette while the Brain is
//! open, each run as the Brain intent it names.

use systemprompt_ui_views::brain::{BrainIntent, brain_bindings_in};
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::transcript::{Binding, Reach};

use super::super::LiveApp;
use super::brain::{LABEL, intent, is_open};

const BRAIN: &str = "Brain:";

fn plain(app: &LiveApp) -> Vec<(usize, &'static str, BrainIntent)> {
    let table: Vec<Binding<BrainIntent>> = brain_bindings_in(app.locale);
    table
        .iter()
        .enumerate()
        .filter_map(|(i, b)| match b.reach {
            Reach::Palette(title) => b.intent(None).map(|made| (i, title, made)),
            Reach::Chord(_) => None,
        })
        .collect()
}

#[must_use]
pub fn palette_entries(app: &LiveApp) -> Vec<PaletteEntry> {
    if !is_open(app) {
        return Vec::new();
    }
    plain(app)
        .into_iter()
        .map(|(i, title, _)| PaletteEntry::new(format!("{BRAIN}{i}"), title, LABEL))
        .collect()
}

pub fn run_palette(app: &mut LiveApp, id: &str) -> bool {
    let Some(at) = id.strip_prefix(BRAIN).and_then(|n| n.parse::<usize>().ok()) else {
        return false;
    };
    if let Some((_, _, made)) = plain(app).into_iter().find(|(i, ..)| *i == at) {
        intent(app, made);
    }
    true
}
