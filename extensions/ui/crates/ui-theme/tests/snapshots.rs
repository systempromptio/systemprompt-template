//! One snapshot of the kit and the extension groups per theme and scheme.
//! After an intended change to a theme or the mapping, regenerate all four
//! from extensions/ui with the command below, then review the diff under
//! tests/snapshots/:
//!
//! `UPDATE_SNAPSHOTS=1 cargo test -p systemprompt-ui-theme --test snapshots`
//!
//! The snapshots are recorded and compared on Linux only: the toolkit fills
//! some kit fields from the host system, so the same theme renders a different
//! kit on Windows and macOS. The coverage test proves the mapping there.

#![cfg(target_os = "linux")]

mod common;

use std::path::PathBuf;

use systemprompt_ui_theme::{Embedded, UiTheme};

#[test]
fn kit_matches_the_snapshot_per_theme_and_scheme() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots");
    let update = std::env::var_os("UPDATE_SNAPSHOTS").is_some();
    let mut stale = Vec::new();
    for brand in Embedded::ALL {
        for (scheme, dark) in [("light", false), ("dark", true)] {
            let path = dir.join(format!("{}-{scheme}.snap", brand.id()));
            let got = common::render(UiTheme::embedded(brand).tokens(dark));
            if update {
                std::fs::create_dir_all(&dir).expect("create the snapshot directory");
                std::fs::write(&path, &got).expect("write the snapshot");
            } else {
                let want = std::fs::read_to_string(&path).unwrap_or_default();
                let differs = want.lines().zip(got.lines()).position(|(w, g)| w != g);
                let line = differs.or_else(|| {
                    (want.lines().count() != got.lines().count())
                        .then(|| want.lines().count().min(got.lines().count()))
                });
                if let Some(index) = line {
                    stale.push(format!(
                        "{} (first difference at line {})",
                        path.display(),
                        index + 1
                    ));
                }
            }
        }
    }
    assert!(
        stale.is_empty(),
        "snapshots differ (UPDATE_SNAPSHOTS=1 regenerates them): {stale:?}"
    );
}
