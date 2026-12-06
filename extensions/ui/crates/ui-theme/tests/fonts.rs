// DynWork's fonts: Readex Pro and JetBrains Mono ship inside the binary as
// variable TrueType with their weight axes, the body weight is 400, the mono
// stack leads with the mono face, and nothing is fetched from the network.
#![cfg(test)]

use serde_json::Value;
use systemprompt_ui_theme::{Embedded, MONO_SLOT, UiTheme};

fn declaration() -> Value {
    serde_json::from_str(Embedded::Dynwork.declaration()).expect("the declaration parses")
}

fn dynwork() -> &'static UiTheme {
    UiTheme::embedded(Embedded::Dynwork)
}

fn tag(bytes: &[u8], at: usize) -> &[u8] {
    &bytes[at..at + 4]
}

fn be16(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]))
}

const fn be32(bytes: &[u8], at: usize) -> usize {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as usize
}

fn fixed(bytes: &[u8], at: usize) -> f64 {
    f64::from(i32::from_be_bytes([
        bytes[at],
        bytes[at + 1],
        bytes[at + 2],
        bytes[at + 3],
    ])) / 65536.0
}

// The `wght` axis of a variable font's `fvar` table: (min, max).
fn weight_axis(bytes: &[u8]) -> (f64, f64) {
    let table = (0..be16(bytes, 4))
        .map(|index| 12 + index * 16)
        .find(|at| tag(bytes, *at) == b"fvar")
        .expect("a variable font has an fvar table");
    let fvar = be32(bytes, table + 8);
    let axes = be16(bytes, fvar + 8);
    let size = be16(bytes, fvar + 10);
    let first = fvar + be16(bytes, fvar + 4);
    let at = (0..axes)
        .map(|index| first + index * size)
        .find(|at| tag(bytes, *at) == b"wght")
        .expect("a weight axis");
    (fixed(bytes, at + 4), fixed(bytes, at + 12))
}

#[test]
fn readex_pro_and_jetbrains_mono_are_embedded_as_variable_truetype() {
    let fonts = dynwork().fonts();
    assert_eq!(fonts.len(), 2, "one file per face");
    for (name, bytes, range) in [
        ("Readex Pro", fonts[0], (160.0, 700.0)),
        ("JetBrains Mono", fonts[1], (100.0, 800.0)),
    ] {
        assert_eq!(tag(bytes, 0), [0, 1, 0, 0], "{name} is TrueType");
        assert_eq!(weight_axis(bytes), range, "{name}'s weight axis");
    }
}

#[test]
fn the_declared_families_name_the_embedded_faces() {
    let d = declaration();
    let families = &d["type"]["families"];
    assert_eq!(families["ui"][0], "Readex Pro");
    assert_eq!(families["display"][0], "Readex Pro");
    assert_eq!(families["mono"][0], "JetBrains Mono");
    assert!(
        dynwork().brand_family().starts_with("\"Readex Pro\""),
        "{}",
        dynwork().brand_family()
    );
    assert_ne!(MONO_SLOT, "");
}

#[test]
fn the_body_weight_is_400_and_every_other_weight_is_a_medium() {
    let weights = &declaration()["type"]["weights"];
    assert_eq!(weights["normal"].as_u64(), Some(400));
    for step in ["medium", "semibold", "bold"] {
        assert_eq!(weights[step].as_u64(), Some(500), "{step}");
    }
}

#[test]
fn only_the_dynwork_brand_carries_these_faces() {
    assert!(Embedded::ALL.contains(&Embedded::Dynwork));
    assert_eq!(UiTheme::embedded(Embedded::Graphite).fonts().len(), 0);
    assert_eq!(UiTheme::embedded(Embedded::Systemprompt).fonts().len(), 8);
}

// Why: the faces are compiled in (`include_bytes!`), so a declaration or a
// source that names a remote stylesheet or font would be a second way in.
#[test]
fn nothing_loads_from_the_network() {
    let sources = [
        ("the declaration", Embedded::Dynwork.declaration()),
        ("fonts.rs", include_str!("../src/fonts.rs")),
    ];
    for (name, text) in sources {
        for needle in [
            "http://",
            "https://",
            "fonts.googleapis",
            "fonts.gstatic",
            "@import",
        ] {
            assert!(!text.contains(needle), "{name} names {needle}");
        }
    }
}
