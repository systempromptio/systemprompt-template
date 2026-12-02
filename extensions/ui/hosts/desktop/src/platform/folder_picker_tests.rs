//! Tests for the folder dialog: where it opens and what each answer means.

use super::*;

#[test]
fn it_opens_at_a_start_folder_that_exists_and_otherwise_where_the_system_likes() {
    let here = std::env::temp_dir();
    let built = options(&FolderRequest {
        title: "Choose a folder".to_owned(),
        start: Some(here.clone()),
    });
    assert_eq!(built.title, "Choose a folder");
    assert_eq!(built.directory, Some(here.clone()));
    let gone = options(&FolderRequest {
        title: "Choose a folder".to_owned(),
        start: Some(here.join(format!("gone-{}", uuid::Uuid::new_v4()))),
    });
    assert_eq!(gone.directory, None);
}
