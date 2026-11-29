//! One snapshot of the kit and the extension groups per theme and scheme.
//! After an intended change to a theme or the mapping, regenerate all four
//! from extensions/ui with the command below, then review the diff under
//! tests/snapshots/:
//!
//! `UPDATE_SNAPSHOTS=1 cargo test -p systemprompt-ui-theme --test snapshots`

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
            } else if std::fs::read_to_string(&path).ok().as_deref() != Some(got.as_str()) {
                stale.push(path.display().to_string());
            }
        }
    }
    assert!(
        stale.is_empty(),
        "snapshots differ (UPDATE_SNAPSHOTS=1 regenerates them): {stale:?}"
    );
}
