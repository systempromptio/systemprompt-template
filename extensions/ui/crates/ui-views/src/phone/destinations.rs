//! The binding seam: one module per destination, each listed once in
//! [`ALL`]. A destination names the feature that admits it, its label and
//! icon in the drawer, the count it shows there, and the page it draws for a
//! route; what it reads lives in the shell's [`Slots`] under its id, put
//! there by the host's feed. The drawer offers a destination only while the
//! instance admits its feature, in the order of [`ALL`].

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;

use systemprompt_mobile::Feature;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};

use super::{PhoneShell, Route};
use crate::frame::SizeClass;

/// One place the drawer opens.
pub trait Destination: Sync {
    fn id(&self) -> &'static str;
    fn feature(&self) -> Feature;
    fn label(&self) -> &'static str;
    fn icon(&self) -> &'static Icon;
    /// The number the drawer shows beside the destination, if any.
    fn count(&self, shell: &PhoneShell) -> Option<u64>;
    /// The page for `route`, whose destination is this one.
    fn page(&self, t: &Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El;
}

/// Every destination this build draws, in the drawer's order.
pub static ALL: &[&dyn Destination] = &[];

#[must_use]
pub fn admitted(features: &[Feature]) -> Vec<&'static dyn Destination> {
    ALL.iter()
        .copied()
        .filter(|destination| features.contains(&destination.feature()))
        .collect()
}

#[must_use]
pub fn find(features: &[Feature], id: &str) -> Option<&'static dyn Destination> {
    admitted(features)
        .into_iter()
        .find(|destination| destination.id() == id)
}

/// What each destination reads, under its id, put there by the host.
#[derive(Default)]
pub struct Slots(BTreeMap<&'static str, Box<dyn Any + Send>>);

impl Slots {
    pub fn put<T: Any + Send>(&mut self, id: &'static str, value: T) {
        self.0.insert(id, Box::new(value));
    }

    #[must_use]
    pub fn get<T: Any>(&self, id: &str) -> Option<&T> {
        self.0.get(id).and_then(|value| value.downcast_ref())
    }

    pub fn get_mut<T: Any>(&mut self, id: &str) -> Option<&mut T> {
        self.0.get_mut(id).and_then(|value| value.downcast_mut())
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

impl fmt::Debug for Slots {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_holds_what_its_destination_put() {
        let mut slots = Slots::default();
        slots.put("runs", 3_u64);
        assert_eq!(slots.get::<u64>("runs"), Some(&3));
        assert_eq!(slots.get::<String>("runs"), None);
        slots.clear();
        assert_eq!(slots.get::<u64>("runs"), None);
    }

    #[test]
    fn nothing_is_offered_that_this_build_does_not_draw() {
        let every = [
            Feature::Chat,
            Feature::Runs,
            Feature::Approvals,
            Feature::Inbox,
            Feature::Documents,
            Feature::Preferences,
        ];
        assert_eq!(admitted(&every).len(), ALL.len());
        assert!(admitted(&[]).is_empty());
    }
}
