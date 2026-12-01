//! What the window can afford on this frame, set by the host before it
//! builds the view: whether the window draws over a live system material
//! (Mica Alt on Windows 11: the backdrop is accepted, the window is
//! focused and transparency is not reduced) and whether the signature
//! moments may run (native bar section 4.2: off under reduced motion,
//! reduced transparency, the CPU renderer and battery saver). The kit's
//! surfaces and effects read it; a view never does. A run that sets
//! nothing (the tour, a headless snap) gets the opaque, still default.

use std::cell::Cell;

/// One frame's affordances.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Environment {
    /// The window clears to transparent over a live system material.
    pub material: bool,
    /// Translucent surfaces may blur what lies behind them; off under
    /// reduced transparency and on the CPU renderer, where every surface is
    /// opaque.
    pub translucent: bool,
    /// The signature moments of section 4.2 may run.
    pub effects: bool,
}

impl Environment {
    // Why: what a host computes from the system's settings and the
    // renderer: a material only while it is drawn, translucency and effects
    // only where nothing asks for less.
    #[must_use]
    pub const fn from_system(
        backdrop_live: bool,
        focused: bool,
        reduced_motion: bool,
        reduced_transparency: bool,
        cpu_renderer: bool,
    ) -> Self {
        let translucent = !reduced_transparency && !cpu_renderer;
        Self {
            material: backdrop_live && focused && translucent,
            translucent,
            effects: translucent && !reduced_motion,
        }
    }
}

thread_local! {
    static NOW: Cell<Environment> = const { Cell::new(Environment {
        material: false,
        translucent: false,
        effects: false,
    }) };
}

/// Sets this frame's environment; the host calls it before the view.
pub fn set(env: Environment) {
    NOW.with(|n| n.set(env));
}

/// This frame's environment.
#[must_use]
pub fn get() -> Environment {
    NOW.with(Cell::get)
}

thread_local! {
    static NATIVE: Cell<bool> = const { Cell::new(false) };
}

/// Whether the host's material is a native view the frame asks for under
/// its root (macOS vibrancy) rather than a backdrop the system draws behind
/// the whole window (Mica Alt on Windows 11); the host sets it with the
/// environment.
pub fn set_native_material(on: bool) {
    NATIVE.with(|n| n.set(on));
}

/// Whether the frame asks for the window's material itself.
#[must_use]
pub fn native_material() -> bool {
    NATIVE.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_transparency_or_the_cpu_renderer_draws_every_surface_opaque() {
        let env = Environment::from_system(true, true, false, true, false);
        assert!(!env.material && !env.translucent && !env.effects);
        let env = Environment::from_system(true, true, false, false, true);
        assert!(!env.material && !env.translucent && !env.effects);
    }

    #[test]
    fn the_host_says_whether_the_frame_asks_for_the_material_itself() {
        assert!(!native_material());
        set_native_material(true);
        assert!(native_material());
        set_native_material(false);
    }

    #[test]
    fn the_material_draws_only_while_the_window_is_focused() {
        assert!(Environment::from_system(true, true, false, false, false).material);
        assert!(!Environment::from_system(true, false, false, false, false).material);
        assert!(!Environment::from_system(false, true, false, false, false).material);
    }

    #[test]
    fn reduced_motion_stops_the_effects_and_keeps_the_material() {
        let env = Environment::from_system(true, true, true, false, false);
        assert!(env.material && env.translucent && !env.effects);
    }
}
