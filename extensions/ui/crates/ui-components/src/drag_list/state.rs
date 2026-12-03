//! A drag in flight: the item held and the place it would land, and which
//! item's move menu is open. The caller keeps one per list; the list writes
//! it as the pointer moves and clears it when the drag ends.

/// The caller's record of a list's drag and its move menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DragState {
    held: Option<usize>,
    over: Option<usize>,
    menu: Option<usize>,
}

impl DragState {
    #[must_use]
    pub const fn held(&self) -> Option<usize> {
        self.held
    }

    // Why: the index the held item lands at if let go now; none while it
    // would stay where it is.
    #[must_use]
    pub fn landing(&self) -> Option<usize> {
        self.over.filter(|over| Some(*over) != self.held)
    }

    #[must_use]
    pub const fn menu(&self) -> Option<usize> {
        self.menu
    }

    pub const fn hold(&mut self, index: usize) {
        self.held = Some(index);
        self.over = Some(index);
    }

    pub const fn hover(&mut self, index: usize) {
        if self.held.is_some() {
            self.over = Some(index);
        }
    }

    // Why: the move a release makes, from the held index to the landing
    // one, and the drag cleared either way.
    pub fn release(&mut self) -> Option<(usize, usize)> {
        let dropped = self.held.zip(self.landing());
        self.held = None;
        self.over = None;
        dropped
    }

    pub const fn cancel(&mut self) {
        self.held = None;
        self.over = None;
    }

    pub const fn open_menu(&mut self, index: usize) {
        self.menu = Some(index);
    }

    pub const fn close_menu(&mut self) {
        self.menu = None;
    }
}

// Why: where a held item lands after travelling `travel` points along
// lines `pitch` apart, clamped to the list's ends.
#[must_use]
pub fn landing(from: usize, travel: f32, pitch: f32, len: usize) -> usize {
    if len == 0 || pitch <= 0.0 || !travel.is_finite() {
        return from;
    }
    let steps = (travel / pitch).round();
    let last = (len - 1) as f32;
    (from as f32 + steps).clamp(0.0, last) as usize
}

pub(super) const fn neighbour(index: usize, later: bool, len: usize) -> Option<usize> {
    if later {
        if index + 1 < len {
            Some(index + 1)
        } else {
            None
        }
    } else {
        index.checked_sub(1)
    }
}
