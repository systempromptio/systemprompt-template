//! Tests for the Save dialog: the name it offers, what each answer means,
//! and the write to the chosen place (`DynWork`'s test/drive/download.test.ts).

use std::path::PathBuf;

use systemprompt_ui_views::components::theme::rune::FileDialogError;

use super::*;

fn request(name: &str) -> SaveRequest {
    SaveRequest {
        title: "Save".to_owned(),
        file_name: name.to_owned(),
        directory: None,
    }
}

fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-save-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    dir
}

#[test]
fn the_dialog_offers_the_documents_name_and_keeps_its_extension() {
    let built = options(&request("Dashboard.html"));
    assert_eq!(built.file_name.as_deref(), Some("Dashboard.html"));
    assert_eq!(
        built.filters,
        vec![("HTML".to_owned(), vec!["html".to_owned()])]
    );
    let pdf = options(&request("Notes.PDF"));
    assert_eq!(
        pdf.filters,
        vec![("PDF".to_owned(), vec!["pdf".to_owned()])]
    );
}

#[test]
fn a_name_without_an_extension_is_offered_unfiltered() {
    assert_eq!(
        options(&request("README")).filters,
        Vec::<(String, Vec<String>)>::new()
    );
}

#[test]
fn each_answer_of_the_dialog_reads_as_an_outcome() {
    let chosen = PathBuf::from("/home/ana/page.html");
    assert_eq!(
        outcome(Ok(Some(chosen.clone()))),
        SaveOutcome::Chosen(chosen)
    );
    assert_eq!(outcome(Ok(None)), SaveOutcome::Closed);
    assert_eq!(
        outcome(Err(FileDialogError("no portal".to_owned()))),
        SaveOutcome::Unavailable("no portal".to_owned())
    );
}

#[test]
fn the_bytes_are_saved_where_the_person_chose() {
    let dir = scratch();
    let target = dir.join("page.html");
    write(&target, b"<h1>Q3</h1>").expect("written");
    assert_eq!(std::fs::read(&target).expect("read back"), b"<h1>Q3</h1>");
    std::fs::remove_dir_all(dir).expect("cleaned");
}

#[test]
fn a_place_it_cannot_write_to_fails_and_leaves_no_file() {
    let dir = scratch();
    let target = dir.join("no").join("such").join("folder").join("x.json");
    assert!(matches!(
        write(&target, b"{}"),
        Err(SaveError::Write { .. })
    ));
    assert!(!target.exists());
    std::fs::remove_dir_all(dir).expect("cleaned");
}
