//! Every element a frame draws, keyed or not, with what the native rules read:
//!
//! its role, its text and the family that drew it, its box, whether it draws a
//! box of its own, an edge, an outline set off from its fill, its corner
//! radius, whether it takes focus and shows the keyboard ring, paints above its
//! siblings or is open.
//!
//! The layout rules read only keyed elements (`layout::Geometry`); a keycap or
//! a glyph of a rolling figure has no key, so the native rules read this.

use systemprompt_ui_components::theme::rune::ElementInfo;

#[derive(Debug, Clone, Default, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent flags a host sets one by one"
)]
pub struct Drawn {
    pub path: String,
    pub parent: Option<usize>,
    pub key: Option<String>,
    pub role: String,
    pub text: Option<String>,
    pub rect: [f32; 4],
    pub family: Option<String>,
    pub boxed: bool,
    pub bordered: bool,
    pub outlined: bool,
    pub radius: f32,
    pub focusable: bool,
    pub focus_ring: bool,
    pub clips: bool,
    pub raised: bool,
    pub expanded: Option<bool>,
}

// Why: an exiting element is gone to a reader, so it is left out and every
// parent index is renumbered into the list that remains.
pub fn drawn(all: &[ElementInfo]) -> Vec<Drawn> {
    let mut at = vec![None; all.len()];
    let mut next = 0;
    for (i, e) in all.iter().enumerate() {
        if !e.exiting {
            at[i] = Some(next);
            next += 1;
        }
    }
    all.iter()
        .filter(|e| !e.exiting)
        .map(|e| Drawn {
            path: e.path.clone(),
            parent: e.parent.and_then(|p| at.get(p).copied().flatten()),
            key: e.key.clone(),
            role: e.role.to_owned(),
            text: e.text.clone(),
            rect: e.rect,
            family: e.text_style.as_ref().and_then(|s| s.family.clone()),
            boxed: e.border_color.is_some() || e.fill.a > 0.0,
            bordered: e.border_color.is_some(),
            outlined: e.border_color.is_some_and(|b| b != e.fill),
            radius: e.radius,
            focusable: e.focusable,
            focus_ring: e.focus_visible,
            clips: e.clips,
            raised: e.raised,
            expanded: e.expanded,
        })
        .collect()
}

// Why: The elements above `i`, nearest first.
pub fn ancestors(all: &[Drawn], i: usize) -> impl Iterator<Item = (usize, &Drawn)> {
    std::iter::successors(all[i].parent, move |&p| all[p].parent).map(move |p| (p, &all[p]))
}

pub fn within(all: &[Drawn], i: usize, outer: usize) -> bool {
    ancestors(all, i).any(|(p, _)| p == outer)
}

pub fn children(all: &[Drawn], i: usize) -> impl Iterator<Item = (usize, &Drawn)> {
    all.iter()
        .enumerate()
        .filter(move |(_, d)| d.parent == Some(i))
}

pub fn name(d: &Drawn) -> &str {
    d.key.as_deref().unwrap_or(&d.path)
}
