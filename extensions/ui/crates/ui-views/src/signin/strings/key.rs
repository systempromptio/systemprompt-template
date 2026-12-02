//! The words of the key review: the first key's cancel and a fingerprint
//! grouped in fours so it can be read aloud and checked by eye.

pub(crate) const CANCEL: &str = "Cancel";

#[must_use]
pub(crate) fn grouped(fingerprint: &str) -> String {
    let (scheme, hex) = fingerprint.split_once(':').unwrap_or(("", fingerprint));
    let chars: Vec<char> = hex.chars().collect();
    let groups: Vec<String> = chars
        .chunks(4)
        .map(|group| group.iter().collect())
        .collect();
    let joined = groups.join(" ");
    if scheme.is_empty() {
        joined
    } else {
        format!("{scheme} {joined}")
    }
}
