//! The pairs the design module's ContrastPair.kt draws, by Android colour
//! name, with the minimum each must meet.

use crate::android::{ANDROID, Source};

pub const TEXT: f64 = 4.5;
pub const EDGE: f64 = 3.0;
const PAIRS: &[(&str, &str, f64)] = &[
    ("on_primary", "primary", TEXT),
    ("on_primary_container", "primary_container", TEXT),
    ("on_secondary", "secondary", TEXT),
    ("on_secondary_container", "secondary_container", TEXT),
    ("on_tertiary_container", "tertiary_container", TEXT),
    ("on_error", "error", TEXT),
    ("on_error_container", "error_container", TEXT),
    ("on_surface", "surface", TEXT),
    ("on_surface", "surface_container_lowest", TEXT),
    ("on_surface", "surface_container_low", TEXT),
    ("on_surface", "surface_container_highest", TEXT),
    ("on_surface", "surface_container_high", TEXT),
    ("on_surface_variant", "surface", TEXT),
    ("on_surface_variant", "surface_container_lowest", TEXT),
    ("on_surface_variant", "surface_container_low", TEXT),
    ("accent_text", "surface", TEXT),
    ("accent_text", "surface_container_lowest", TEXT),
    ("secondary", "surface", TEXT),
    ("error", "surface", TEXT),
    ("error", "surface_container_lowest", TEXT),
    ("inverse_on_surface", "inverse_surface", TEXT),
    ("on_brand", "brand", TEXT),
    ("outline", "surface", EDGE),
    ("outline", "surface_container_lowest", EDGE),
    ("brand", "surface_container_lowest", EDGE),
];

const STATUSES: &[&str] = &["running", "waiting", "succeeded", "failed", "denied"];

pub fn drawn_pairs() -> Vec<(String, String, f64)> {
    let mut pairs: Vec<(String, String, f64)> = PAIRS
        .iter()
        .map(|(fg, bg, min)| ((*fg).to_owned(), (*bg).to_owned(), *min))
        .collect();
    for status in STATUSES {
        let fg = format!("status_{status}_fg");
        let container = format!("status_{status}_container");
        pairs.push((fg.clone(), "surface".to_owned(), TEXT));
        pairs.push((fg.clone(), "surface_container_lowest".to_owned(), TEXT));
        pairs.push((
            format!("status_{status}_on_container"),
            container.clone(),
            TEXT,
        ));
        pairs.push((fg, container, EDGE));
    }
    pairs
}

pub fn role_of(name: &str) -> Option<&'static str> {
    ANDROID
        .iter()
        .find(|(row, _)| *row == name)
        .and_then(|(_, source)| match source {
            Source::Role(role) => Some(*role),
            _ => None,
        })
}
