//! Tests for the folder dialog: where it opens and what each answer means.

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune::FileDialogError;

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

#[test]
fn each_answer_reads_as_an_outcome_and_as_the_events_result() {
    let folder = PathBuf::from("/home/ana/project");
    let chosen = outcome(Ok(Some(folder.clone())));
    assert_eq!(chosen, FolderOutcome::Chosen(folder.clone()));
    assert_eq!(chosen.into_result(), Ok(Some(folder)));
    assert_eq!(outcome(Ok(None)).into_result(), Ok(None));
    assert_eq!(
        outcome(Err(FileDialogError("no portal".to_owned()))).into_result(),
        Err("no portal".to_owned())
    );
}
