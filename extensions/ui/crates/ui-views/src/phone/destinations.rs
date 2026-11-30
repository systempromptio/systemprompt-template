//! The binding seam: one module per destination, each listed once in
//! [`ALL`]. A destination names the feature that admits it, its label and
//! icon in the drawer, the count it shows there, and the page it draws for a
//! route; what it reads lives in the shell's [`Slots`] under its id, put
//! there by the host's feed. The drawer lists every destination in the
//! order of [`ALL`]; one whose feature the instance does not admit is drawn
//! disabled with its reason and cannot be opened.

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt;

use systemprompt_mobile::Feature;
use systemprompt_screens::brain::Availability;
use systemprompt_screens::destinations::{DestinationAdmission, NotAdmittedReason};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, Icon};

use super::{PhoneSession, PhoneShell, Route};
use crate::frame::{SizeClass, admission_reason, availability_reason};

/// One place the drawer opens. Its `id` and `label` are its line in
/// `destinations.tsv` (`registry::entry`), which a test holds equal.
pub trait Destination: Sync {
    fn id(&self) -> &'static str;
    fn feature(&self) -> Feature;
    fn label(&self) -> &'static str;
    fn icon(&self) -> &'static Icon;
    /// The number the drawer shows beside the destination, if any.
    fn count(&self, shell: &PhoneShell) -> Option<u64>;
    /// The page for `route`, whose destination is this one.
    fn page(&self, t: &'static Tokens, shell: &PhoneShell, route: &Route, size: SizeClass) -> El;
    /// Whether the drawer lists it at its foot; a destination reached only
    /// from another (a conversation, a run) is not listed there.
    fn in_drawer(&self) -> bool {
        true
    }
    /// What the frame docks at the foot of `route`'s page (a composer).
    fn composer(
        &self,
        _t: &'static Tokens,
        _shell: &PhoneShell,
        _route: &Route,
        _size: SizeClass,
    ) -> Option<El> {
        None
    }
    /// The session header `route`'s page shows in the bar.
    fn header(
        &self,
        _t: &'static Tokens,
        _shell: &PhoneShell,
        _route: &Route,
        _size: SizeClass,
    ) -> Option<El> {
        None
    }
}

/// Every destination this build draws, in the drawer's order.
pub static ALL: &[&dyn Destination] = &[
    &super::approvals::APPROVALS,
    &super::inbox::INBOX,
    &super::schedules::SCHEDULES,
    &super::chat::CHAT,
    &super::runs::RUNS,
];

#[must_use]
pub fn admitted(features: &[Feature]) -> Vec<&'static dyn Destination> {
    ALL.iter()
        .copied()
        .filter(|destination| features.contains(&destination.feature()))
        .collect()
}

/// Why `feature` cannot be opened here, in the frame's own words: nothing
/// is admitted before a session, and after one a feature the instance does
/// not admit is one it does not offer. `None` when it is admitted.
#[must_use]
pub fn unavailable(session: &PhoneSession, feature: Feature) -> Option<String> {
    if !session.signed_in {
        return availability_reason(Availability::Detached);
    }
    if session.admitted.contains(&feature) {
        return None;
    }
    admission_reason(DestinationAdmission::NotAdmitted(
        NotAdmittedReason::ExtensionNotAdmitted,
    ))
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

    #[test]
    fn an_unadmitted_feature_says_why() {
        let signed_out = PhoneSession::default();
        assert!(unavailable(&signed_out, Feature::Runs).is_some());
        let signed_in = PhoneSession {
            signed_in: true,
            admitted: vec![Feature::Runs],
            ..PhoneSession::default()
        };
        assert_eq!(unavailable(&signed_in, Feature::Runs), None);
        assert!(unavailable(&signed_in, Feature::Approvals).is_some());
    }
}
