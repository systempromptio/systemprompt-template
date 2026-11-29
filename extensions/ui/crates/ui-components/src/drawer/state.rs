//! A drawer's open fraction, owned by the caller: one value from 0 (closed)
//! to 1 (open) that a toggle sets to an end and a drag sets directly. The
//! panel's offset and the scrim's opacity both follow it on one spring, so a
//! toggle that reverses mid-flight and a drag that lets go both carry the
//! speed they had.

// Why: a release projects the drag this many events ahead at its last
// speed, so a flick decides the side, not only where the finger stopped.
const PROJECT: f32 = 6.0;
// Why: past halfway a release opens.
const HALF: f32 = 0.5;

/// Whether the drawer is open and where a drag holds it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DrawerState {
    open: bool,
    drag: Option<Drag>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Drag {
    at: f32,
    speed: f32,
}

impl DrawerState {
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    #[must_use]
    pub fn fraction(&self) -> f32 {
        self.drag
            .map_or(if self.open { 1.0 } else { 0.0 }, |d| d.at)
    }

    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn open(&mut self) {
        self.open = true;
        self.drag = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.drag = None;
    }

    pub fn toggle(&mut self) {
        if self.open { self.close() } else { self.open() }
    }

    // Why: A drag holds the drawer at `fraction` (clamped), remembering how
    // far it moved since the last event as its speed.
    pub fn drag_to(&mut self, fraction: f32) {
        let at = fraction.clamp(0.0, 1.0);
        let last = self.drag.map_or(self.fraction(), |d| d.at);
        self.drag = Some(Drag {
            at,
            speed: at - last,
        });
    }

    // Why: Lets a drag go: the drawer settles open or closed by where the
    // drag would reach at its speed, from where it is.
    pub fn release(&mut self) {
        if let Some(d) = self.drag.take() {
            self.open = d.at + d.speed * PROJECT > HALF;
        }
    }
}
