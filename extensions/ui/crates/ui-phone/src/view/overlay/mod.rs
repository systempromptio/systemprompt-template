//! The overlay layer: what stands over the page stack and under the drawer.
//!
//! Every screen reaches it through [`super::Ctx::overlay`]. A shared view
//! opens its menus, dialogs and popovers into [`Overlay::layer`], the same
//! layer argument the desktop hands it. The phone's own presentations are
//! [`Overlay::sheet`], a bottom sheet for a menu or a picker, and
//! [`Overlay::confirm`], a centred dialog for a confirmation; the toasts
//! queued in the state are drawn above both. The shell drains the layer once
//! the page is drawn ([`Overlay::drain`]).

mod artifact_sheet;
mod sheet;
mod toasts;

use std::cell::Cell;
use std::ops::{Deref, DerefMut};

use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::theme::rune::El;

pub use artifact_sheet::{ARTIFACT_SHEET_KEY, ARTIFACT_SHEET_MIC_KEY};
pub use sheet::{SHEET_GRABBER_SUFFIX, SHEET_SUFFIX, Sheet};
pub use toasts::TOASTS_KEY;

use super::Ctx;
use crate::state::PhoneState;

/// The elements a frame's screens opened over the page.
#[derive(Default)]
pub struct Overlay {
    els: Cell<Vec<El>>,
}

impl std::fmt::Debug for Overlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Overlay").finish_non_exhaustive()
    }
}

/// The layer lent to a view. What it pushed goes back as it is dropped,
/// ahead of anything opened through the overlay while it was out.
pub struct Layer<'a> {
    home: &'a Cell<Vec<El>>,
    held: Vec<El>,
}

impl std::fmt::Debug for Layer<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Layer")
            .field("held", &self.held.len())
            .finish_non_exhaustive()
    }
}

impl Deref for Layer<'_> {
    type Target = Vec<El>;

    fn deref(&self) -> &Vec<El> {
        &self.held
    }
}

impl DerefMut for Layer<'_> {
    fn deref_mut(&mut self) -> &mut Vec<El> {
        &mut self.held
    }
}

impl Drop for Layer<'_> {
    fn drop(&mut self) {
        let mut held = std::mem::take(&mut self.held);
        held.append(&mut self.home.take());
        self.home.set(held);
    }
}

/// What a confirmation asks, in the words the caller's catalogue gave.
#[derive(Debug, Clone)]
pub struct Confirm {
    pub key: &'static str,
    pub title: String,
    pub body: String,
    pub cancel: String,
    pub accept: String,
    pub destructive: bool,
}

impl Overlay {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // Why: the layer argument of a shared view (`&mut c.overlay.layer()`).
    #[must_use]
    pub fn layer(&self) -> Layer<'_> {
        Layer {
            home: &self.els,
            held: self.els.take(),
        }
    }

    // Why: a menu or a picker at the foot of the screen.
    pub fn sheet(&self, c: &Ctx<'_>, s: &PhoneState, sheet: Sheet) {
        self.layer().extend(sheet.build(c, s));
    }

    // Why: a confirmation, centred. Cancel stands first and takes focus when
    // the answer destroys something; back and a press outside cancel.
    pub fn confirm(
        &self,
        c: &Ctx<'_>,
        ask: Confirm,
        cancel: impl Fn(&mut PhoneState) + Clone + 'static,
        confirm: impl Fn(&mut PhoneState) + 'static,
    ) {
        let kind = if ask.destructive {
            ActionKind::Danger
        } else {
            ActionKind::Primary
        };
        Dialog::new(ask.key, ask.title)
            .size_class(c.size)
            .open(true)
            .description(ask.body)
            .on_close(cancel.clone())
            .action(DialogAction::new(format!("{}-cancel", ask.key), ask.cancel).on_press(cancel))
            .action(
                DialogAction::new(format!("{}-confirm", ask.key), ask.accept)
                    .kind(kind)
                    .on_press(confirm),
            )
            .build(c.t, &mut self.layer());
    }

    // Why: everything opened this frame, the toasts last so they stand over
    // a sheet; the shell mounts it over the stack and under the drawer.
    #[must_use]
    pub fn drain(&self, c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
        if let Some(sheet) = artifact_sheet::sheet(c, s) {
            self.sheet(c, s, sheet);
        }
        let mut els = self.els.take();
        els.extend(toasts::region(c, s));
        els
    }
}
