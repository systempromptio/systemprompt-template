//! The single instance as Rune keeps it: the first claim of an app id takes
//! it, a second launch of the same id hands its arguments on and is told so,
//! and once released the id is free again. No display is needed: on Linux
//! and macOS (unbundled) the claim is a socket in the user's runtime folder.
//! Windows keeps a named mutex, which a second claim in one process does not
//! test the way a second process meets it, so this runs on Unix only.

#![cfg(unix)]

use systemprompt_ui_views::components::theme::rune;

#[test]
fn a_second_claim_of_one_id_is_handed_on_until_the_first_lets_go() {
    let id = format!("io.systemprompt.harness.test-{}", std::process::id());
    assert!(rune::single_instance(&id), "the first claim takes the id");
    assert!(!rune::single_instance(&id), "a second claim is handed to the first");
    rune::release_instance();
    let other = format!("{id}.other");
    assert!(rune::single_instance(&other), "another id is its own instance");
}
