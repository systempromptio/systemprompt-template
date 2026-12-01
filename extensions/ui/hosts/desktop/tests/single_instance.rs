//! The single instance as Rune keeps it: the first claim of an app id takes
//! it, a second launch of the same id hands its arguments on and is told so,
//! and once released the id is free again. No display is needed: on Linux
//! and macOS (unbundled) the claim is a socket in the user's runtime folder.
//! Windows keeps a named mutex, which a second claim in one process does not
//! test the way a second process meets it, so this runs on Unix only.

#![cfg(unix)]

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune;

// Why: Rune leaves a claim's lock and socket in the runtime folder for the
// next process of the app; a test's ids are its own process's, so nothing
// ever claims them again and they are removed when the test ends, pass or
// fail. Left behind, three files a run filled the folder's inodes.
struct Claims(Vec<String>);

impl Drop for Claims {
    fn drop(&mut self) {
        rune::release_instance();
        let Some(folder) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from) else {
            return;
        };
        for id in &self.0 {
            for suffix in ["lock", "sock"] {
                // Why: discard-ok: a file Rune did not make on this system
                // is not there to remove.
                drop(std::fs::remove_file(
                    folder.join(format!("rune-instance-{id}.{suffix}")),
                ));
            }
        }
    }
}

#[test]
fn a_second_claim_of_one_id_is_handed_on_until_the_first_lets_go() {
    let id = format!("io.systemprompt.harness.test-{}", std::process::id());
    let other = format!("{id}.other");
    let _claims = Claims(vec![id.clone(), other.clone()]);
    assert!(rune::single_instance(&id), "the first claim takes the id");
    assert!(
        !rune::single_instance(&id),
        "a second claim is handed to the first"
    );
    rune::release_instance();
    assert!(
        rune::single_instance(&other),
        "another id is its own instance"
    );
}
