//! The options of an IANA zone picker: the listed zones, with a stored zone
//! the list does not hold kept as an option of its own instead of vanishing.

#[cfg(test)]
mod tests;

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
