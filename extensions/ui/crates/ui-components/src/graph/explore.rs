//! Exploring a graph: folding and unfolding hubs, the focused neighbourhood,
//! the search matches and framing a set of nodes.

use std::collections::BTreeSet;

use super::{FocusDepth, GraphLayout, GraphState, ZOOM_MAX, ZOOM_MIN};

const FIT_MARGIN: f32 = 0.08;

impl GraphState {
    pub fn expand(&mut self, id: &str) -> bool {
        self.expanded.insert(id.to_owned())
    }

    pub fn collapse(&mut self, id: &str) -> bool {
        self.expanded.remove(id)
    }

    pub fn toggle_expanded(&mut self, id: &str) -> bool {
        if self.collapse(id) {
            false
        } else {
            self.expand(id)
        }
    }

    #[must_use]
    pub fn is_expanded(&self, id: &str) -> bool {
        self.expanded.contains(id)
    }

    pub fn focus_on(&mut self, id: &str, depth: FocusDepth) {
        self.spotlight = Some((id.to_owned(), depth));
    }

    pub fn clear_focus(&mut self) -> bool {
        self.spotlight.take().is_some()
    }

    pub fn cycle_focus(&mut self, id: &str) -> Option<FocusDepth> {
        let next = match &self.spotlight {
            Some((on, FocusDepth::One)) if on == id => Some(FocusDepth::Two),
            Some((on, FocusDepth::Two)) if on == id => None,
            _ => Some(FocusDepth::One),
        };
        match next {
            Some(depth) => self.focus_on(id, depth),
            None => self.spotlight = None,
        }
        next
    }

    pub fn set_matches(&mut self, ids: impl IntoIterator<Item = String>) {
        self.matches = Some(ids.into_iter().collect());
    }

    pub fn clear_matches(&mut self) -> bool {
        self.matches.take().is_some()
    }

    #[must_use]
    pub fn is_match(&self, id: &str) -> Option<bool> {
        self.matches.as_ref().map(|set| set.contains(id))
    }

    pub fn fit_to(&mut self, placed: &GraphLayout, ids: &BTreeSet<String>, size: [f32; 2]) -> bool {
        let Some((pan, zoom)) = fit(placed, ids, size) else {
            return false;
        };
        self.pan = pan;
        self.zoom = zoom;
        true
    }
}

#[must_use]
pub fn fit(
    placed: &GraphLayout,
    ids: &BTreeSet<String>,
    size: [f32; 2],
) -> Option<([f32; 2], f32)> {
    let [wide, high] = size;
    let mut low = [f32::INFINITY; 2];
    let mut top = [f32::NEG_INFINITY; 2];
    for id in ids {
        let Some(at) = placed.point(id) else {
            continue;
        };
        let reach = placed.radius(id);
        low = [low[0].min(at[0] - reach), low[1].min(at[1] - reach)];
        top = [top[0].max(at[0] + reach), top[1].max(at[1] + reach)];
    }
    if !(low[0].is_finite() && top[0].is_finite() && wide > 0.0 && high > 0.0) {
        return None;
    }
    let share = FIT_MARGIN.mul_add(-2.0, 1.0);
    let room = [wide * share, high * share];
    let span = [
        (top[0] - low[0]).max(f32::EPSILON),
        (top[1] - low[1]).max(f32::EPSILON),
    ];
    let zoom = (room[0] / span[0])
        .min(room[1] / span[1])
        .clamp(ZOOM_MIN, ZOOM_MAX);
    let middle = [f32::midpoint(low[0], top[0]), f32::midpoint(low[1], top[1])];
    let pan = [
        (wide / 2.0 - middle[0]) * zoom,
        (high / 2.0 - middle[1]) * zoom,
    ];
    Some((pan, zoom))
}
