//! The options of an IANA zone picker: the listed zones, with a stored zone
//! the list does not hold kept as an option of its own instead of vanishing.

mod strings;
mod view;

pub use view::{ZonePicker, ZoneState};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod view_tests;

#[must_use]
pub fn zone_options(stored: &str, listed: &[&str]) -> Vec<String> {
    let mut options: Vec<String> = listed.iter().map(|z| (*z).to_owned()).collect();
    if !stored.is_empty() && !listed.contains(&stored) {
        options.push(stored.to_owned());
    }
    options
}

#[must_use]
pub fn selected(stored: &str, options: &[String]) -> Option<usize> {
    options.iter().position(|z| z == stored)
}

// Why: the options a search keeps, by index: each word of the search found
// in the zone, case and the underscore for a space not counting.
#[must_use]
pub fn matching(options: &[String], search: &str) -> Vec<usize> {
    let fold = |s: &str| s.to_lowercase().replace('_', " ");
    let words: Vec<String> = search.split_whitespace().map(fold).collect();
    options
        .iter()
        .enumerate()
        .filter(|(_, zone)| {
            let zone = fold(zone);
            words.iter().all(|w| zone.contains(w.as_str()))
        })
        .map(|(index, _)| index)
        .collect()
}
