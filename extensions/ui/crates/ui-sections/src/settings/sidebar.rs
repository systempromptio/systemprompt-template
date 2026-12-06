//! Which destinations the sidebar's foot keeps in view, in the person's
//! order.
//!
//! Settings is always last and never in the list; every destination not
//! pinned waits behind the foot's More row. Saved ids this build does not
//! list are passed over, and a destination new to the build lands behind
//! More until the person pins it.

pub const SETTINGS_DESTINATION: &str = "settings";

pub const DEFAULT_PINNED: [&str; 7] = [
    "drive",
    "brain",
    "scheduled",
    "messages",
    "crm",
    "seo",
    "notifications",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shift {
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SidebarChange {
    Pin(String),
    Unpin(String),
    Move(String, Shift),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarPins {
    pinned: Vec<String>,
}

impl Default for SidebarPins {
    fn default() -> Self {
        Self {
            pinned: DEFAULT_PINNED.iter().map(|id| (*id).to_owned()).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arranged<T> {
    pub pinned: Vec<T>,
    pub more: Vec<T>,
    pub settings: Option<T>,
}

impl SidebarPins {
    #[must_use]
    pub fn from_saved(saved: &[String]) -> Self {
        let mut pinned: Vec<String> = Vec::with_capacity(saved.len());
        for id in saved {
            if !id.is_empty() && id != SETTINGS_DESTINATION && !pinned.contains(id) {
                pinned.push(id.clone());
            }
        }
        Self { pinned }
    }

    #[must_use]
    pub fn ids(&self) -> &[String] {
        &self.pinned
    }

    #[must_use]
    pub fn is_pinned(&self, id: &str) -> bool {
        self.pinned.iter().any(|p| p == id)
    }

    // Why: an edit is made over the destinations listed now, so a saved id
    // absent from the current list never holds a place a move would step over.
    pub fn apply(&mut self, change: &SidebarChange, listed: &[&str]) -> bool {
        let before = self.pinned.clone();
        self.pinned.retain(|id| listed.contains(&id.as_str()));
        match change {
            SidebarChange::Pin(id) => {
                if id != SETTINGS_DESTINATION
                    && listed.contains(&id.as_str())
                    && !self.is_pinned(id)
                {
                    self.pinned.push(id.clone());
                }
            },
            SidebarChange::Unpin(id) => self.pinned.retain(|p| p != id),
            SidebarChange::Move(id, shift) => {
                if let Some(at) = self.pinned.iter().position(|p| p == id) {
                    match shift {
                        Shift::Up if at > 0 => self.pinned.swap(at, at - 1),
                        Shift::Down if at + 1 < self.pinned.len() => self.pinned.swap(at, at + 1),
                        Shift::Up | Shift::Down => {},
                    }
                }
            },
        }
        self.pinned != before
    }

    #[must_use]
    pub fn arrange<T>(&self, items: Vec<T>, id: impl Fn(&T) -> &str) -> Arranged<T> {
        let mut settings = None;
        let mut slots: Vec<Option<T>> = self.pinned.iter().map(|_| None).collect();
        let mut more = Vec::new();
        for item in items {
            let key = id(&item);
            if key == SETTINGS_DESTINATION {
                settings = Some(item);
            } else if let Some(at) = self.pinned.iter().position(|p| p == key) {
                match slots.get_mut(at) {
                    Some(slot) if slot.is_none() => *slot = Some(item),
                    _ => more.push(item),
                }
            } else {
                more.push(item);
            }
        }
        Arranged {
            pinned: slots.into_iter().flatten().collect(),
            more,
            settings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTED: [&str; 10] = [
        "drive",
        "brain",
        "governance",
        "scheduled",
        "messages",
        "crm",
        "pages",
        "seo",
        "notifications",
        "settings",
    ];

    fn ids(arranged: &Arranged<&'static str>) -> (Vec<&'static str>, Vec<&'static str>) {
        (arranged.pinned.clone(), arranged.more.clone())
    }

    #[test]
    fn the_default_pins_seven_and_keeps_the_rest_behind_more() {
        let arranged = SidebarPins::default().arrange(LISTED.to_vec(), |d| d);
        let (pinned, more) = ids(&arranged);
        assert_eq!(pinned, DEFAULT_PINNED.to_vec());
        assert_eq!(more, ["governance", "pages"]);
        assert_eq!(arranged.settings, Some("settings"));
    }

    #[test]
    fn pin_appends_and_unpin_moves_behind_more() {
        let mut pins = SidebarPins::default();
        assert!(pins.apply(&SidebarChange::Pin("pages".to_owned()), &LISTED));
        assert_eq!(pins.ids().last().map(String::as_str), Some("pages"));
        assert!(pins.apply(&SidebarChange::Unpin("drive".to_owned()), &LISTED));
        let (pinned, more) = ids(&pins.arrange(LISTED.to_vec(), |d| d));
        assert!(!pinned.contains(&"drive"));
        assert_eq!(more, ["drive", "governance"]);
        assert!(!pins.apply(&SidebarChange::Unpin("drive".to_owned()), &LISTED));
    }

    #[test]
    fn settings_is_never_pinned_nor_removed() {
        let mut pins = SidebarPins::default();
        assert!(!pins.apply(&SidebarChange::Pin("settings".to_owned()), &LISTED));
        assert!(!pins.is_pinned("settings"));
        let saved = SidebarPins::from_saved(&["settings".to_owned(), "seo".to_owned()]);
        assert_eq!(saved.ids(), ["seo"]);
        let arranged = saved.arrange(LISTED.to_vec(), |d| d);
        assert_eq!(arranged.settings, Some("settings"));
    }

    #[test]
    fn moves_step_one_place_and_stop_at_the_ends() {
        let mut pins = SidebarPins::default();
        assert!(pins.apply(&SidebarChange::Move("brain".to_owned(), Shift::Up), &LISTED));
        assert_eq!(pins.ids()[..2], ["brain".to_owned(), "drive".to_owned()]);
        assert!(!pins.apply(&SidebarChange::Move("brain".to_owned(), Shift::Up), &LISTED));
        assert!(!pins.apply(
            &SidebarChange::Move("notifications".to_owned(), Shift::Down),
            &LISTED
        ));
        assert!(pins.apply(
            &SidebarChange::Move("brain".to_owned(), Shift::Down),
            &LISTED
        ));
        assert_eq!(pins.ids()[..2], ["drive".to_owned(), "brain".to_owned()]);
        assert!(!pins.apply(&SidebarChange::Move("pages".to_owned(), Shift::Up), &LISTED));
    }

    #[test]
    fn unknown_saved_ids_are_passed_over() {
        let saved: Vec<String> = ["retired", "seo", "seo", "", "drive"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let mut pins = SidebarPins::from_saved(&saved);
        let (pinned, _) = ids(&pins.arrange(LISTED.to_vec(), |d| d));
        assert_eq!(pinned, ["seo", "drive"]);
        assert!(pins.apply(&SidebarChange::Move("seo".to_owned(), Shift::Down), &LISTED));
        assert_eq!(pins.ids(), ["drive", "seo"]);
    }

    #[test]
    fn a_destination_new_to_the_build_lands_behind_more() {
        let pins = SidebarPins::from_saved(&["drive".to_owned()]);
        let mut listed = LISTED.to_vec();
        listed.insert(1, "atlas");
        let (pinned, more) = ids(&pins.arrange(listed, |d| d));
        assert_eq!(pinned, ["drive"]);
        assert!(more.contains(&"atlas"));
    }
}
