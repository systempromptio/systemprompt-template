//! Paths shown and resolved by the panels: a display name is the last
//! component, and a path resolved under a folder never leaves it.

use std::path::Path;

use systemprompt_harness::client::screen::drive::local_path;
use systemprompt_harness_views::app::paths::display_name;

#[test]
fn a_relative_path_is_joined_under_its_folder() {
    let root = Path::new("/work/sync");
    assert_eq!(
        local_path(root, "notes/today.md"),
        Some(root.join("notes").join("today.md"))
    );
}

#[test]
fn a_path_that_would_leave_its_folder_is_refused() {
    let root = Path::new("/work/sync");
    for escape in [
        "../outside.md",
        "notes/../../outside.md",
        "/etc/passwd",
        "C:\\Windows\\file",
        "\\\\server\\share",
        "notes//x",
        "./x",
        "",
    ] {
        assert_eq!(local_path(root, escape), None, "{escape:?}");
    }
}

#[test]
fn a_display_name_is_the_last_component_and_a_root_shows_whole() {
    assert_eq!(display_name(Path::new("/home/me/project")), "project");
    assert_eq!(display_name(Path::new("/home/me/project/")), "project");
    assert_eq!(display_name(Path::new("single")), "single");
    assert_eq!(display_name(Path::new("/")), "/");
}
