//! A multiselect's picked set where a field may hold "all": every choice counts
//! as picked until one is unpicked, and picking them all again returns to
//! "all", so a choice added later is included.

mod strings;
#[cfg(test)]
mod tests;
mod view;
#[cfg(test)]
mod view_tests;

pub use strings::MultiWords;
pub use view::{MultiChoice, MultiSelect};

/// What a multiselect holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    All,
    Some(Vec<String>),
}

/// A multiselect over a list of choice values, with or without the "all"
/// default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiPick {
    choices: Vec<String>,
    all_default: bool,
}

impl MultiPick {
    pub const fn new(choices: Vec<String>, all_default: bool) -> Self {
        Self {
            choices,
            all_default,
        }
    }

    #[must_use]
    pub fn picked(&self, value: &Pick) -> Vec<String> {
        match value {
            Pick::All if self.all_default => self.choices.clone(),
            Pick::All => Vec::new(),
            Pick::Some(items) => items.clone(),
        }
    }

    #[must_use]
    pub fn is_picked(&self, value: &Pick, choice: &str) -> bool {
        self.picked(value).iter().any(|item| item == choice)
    }

    #[must_use]
    pub fn toggled(&self, value: &Pick, choice: &str) -> Pick {
        let mut next = self.picked(value);
        if let Some(at) = next.iter().position(|item| item == choice) {
            next.remove(at);
        } else {
            next.push(choice.to_owned());
        }
        let everything = self.choices.iter().all(|item| next.contains(item));
        if self.all_default && everything {
            Pick::All
        } else {
            Pick::Some(next)
        }
    }
}
