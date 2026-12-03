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
    let words: Vec<String> = search.split_whitespace().map(fold).collect();
    options
        .iter()
        .enumerate()
        .filter(|(_, zone)| words.iter().all(|w| holds(zone, w)))
        .map(|(index, _)| index)
        .collect()
}

fn fold(s: &str) -> String {
    s.to_lowercase().replace('_', " ")
}

// Why: run for every zone on every frame the picker is drawn, so an ASCII
// zone (every IANA name is one) is compared in place against the folded
// word instead of being folded into a fresh copy first.
fn holds(zone: &str, word: &str) -> bool {
    if !zone.is_ascii() || !word.is_ascii() {
        return fold(zone).contains(word);
    }
    let fold_byte = |b: u8| {
        if b == b'_' {
            b' '
        } else {
            b.to_ascii_lowercase()
        }
    };
    let word = word.as_bytes();
    word.is_empty()
        || zone
            .as_bytes()
            .windows(word.len())
            .any(|w| w.iter().zip(word).all(|(a, b)| fold_byte(*a) == *b))
}
