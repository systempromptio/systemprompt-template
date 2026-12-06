//! The project a window opens on: a folder the person chose, else the
//! default work folder (`<Documents>/systemprompt`), made at launch and kept
//! as the project and the first recent folder; never the home directory, a
//! directory named on the command line or any folder the app came across. A
//! window whose default folder could not be made reads no list, and only
//! then does a send ask for a folder, keeping its draft.

use std::path::PathBuf;

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerIntent, SendPhase};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::{PickerIntent, PickerKind};
use systemprompt_ui_views::transcript::RowRef;

use super::super::launch::{DEFAULT_FOLDER, default_folder, first_project, launch_project};
use super::super::{Effect, Event, LiveApp, Prefs, Start, intents, projects};
use super::{account, failed};

fn unchosen() -> LiveApp {
    LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        ..Start::default()
    })
}

fn here() -> PathBuf {
    std::env::temp_dir()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("harness-project-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    dir
}

#[test]
fn a_first_launch_makes_the_default_folder_and_adopts_it() {
    let documents = scratch("first");
    let home = scratch("first-home");
    let folder = documents.join(DEFAULT_FOLDER);
    let mut prefs = Prefs::default();
    let project = launch_project(&mut prefs, &home, Some(documents.clone()));
    assert_eq!(project.as_deref(), Some(folder.as_path()));
    assert!(folder.is_dir());
    assert_eq!(prefs.project.as_deref(), Some(folder.as_path()));
    assert_eq!(prefs.recent_projects, vec![folder.clone()]);
    let app = LiveApp::new(Start {
        accounts: account(AccountStatus::SignedIn),
        project,
        prefs,
        ..Start::default()
    });
    assert_eq!(app.prefs().project.as_deref(), Some(folder.as_path()));
    assert_eq!(app.prefs().recent_projects.first(), Some(&folder));
}

#[test]
fn with_no_documents_folder_the_default_sits_under_home() {
    let home = scratch("no-documents");
    assert_eq!(default_folder(None, &home), home.join(DEFAULT_FOLDER));
    let mut prefs = Prefs::default();
    let project = launch_project(&mut prefs, &home, None);
    assert_eq!(project, Some(home.join(DEFAULT_FOLDER)));
}

#[test]
fn a_chosen_project_is_kept_and_a_stray_one_gives_way_to_the_default() {
    let documents = scratch("kept");
    let chosen = scratch("kept-chosen");
    let stray = scratch("kept-stray");
    let home = scratch("kept-home");
    let mut prefs = Prefs {
        project: Some(chosen.clone()),
        recent_projects: vec![stray.clone(), chosen.clone()],
        ..Prefs::default()
    };
    let project = launch_project(&mut prefs, &home, Some(documents.clone()));
    assert_eq!(project.as_ref(), Some(&chosen));
    assert_eq!(prefs.recent_projects.first(), Some(&chosen));
    let mut prefs = Prefs {
        project: Some(stray),
        ..Prefs::default()
    };
    let project = launch_project(&mut prefs, &home, Some(documents.clone()));
    assert_eq!(project, Some(documents.join(DEFAULT_FOLDER)));
}

#[test]
fn a_default_folder_that_cannot_be_made_adopts_nothing() {
    let documents = scratch("blocked");
    let home = scratch("blocked-home");
    let blocker = documents.join(DEFAULT_FOLDER);
    std::fs::write(&blocker, b"a file where the folder would go").unwrap_or_else(|e| panic!("{e}"));
    let mut prefs = Prefs::default();
    assert_eq!(launch_project(&mut prefs, &home, Some(documents)), None);
    assert_eq!(prefs.project, None);
    assert!(prefs.recent_projects.is_empty());
}

#[test]
fn a_window_without_a_project_reads_no_list() {
    let mut app = unchosen();
    assert!(app.project.is_none());
    assert!(!app.listing);
    let effects = app.take_effects();
    assert!(!effects.iter().any(|e| matches!(e, Effect::ListSessions(_))));
    assert!(effects.iter().any(|e| matches!(e, Effect::LoadModels)));
    assert_eq!(app.prefs().project, None);
}

#[test]
fn only_when_the_default_folder_failed_does_a_send_ask_for_one() {
    let mut app = unchosen();
    app.take_effects();
    app.composer.draft = TextEdit::new("Explain this project");
    intents::composer(&mut app, ComposerIntent::Send);
    assert!(matches!(&app.take_effects()[..], [Effect::ChooseProject]));
    assert_eq!(app.composer.phase, SendPhase::Idle);
    app.on(Event::ProjectChosen(Ok(None)));
    assert!(app.project.is_none());
    assert_eq!(app.take_effects().len(), 0);
    app.on(Event::ProjectChosen(Ok(Some(here()))));
    assert_eq!(app.project, Some(here()));
    assert_eq!(app.composer.draft.text, "Explain this project");
    assert!(
        matches!(&app.take_effects()[..], [Effect::FocusInput, Effect::ListSessions(dir)] if *dir == here())
    );
    intents::composer(&mut app, ComposerIntent::Send);
    assert!(
        matches!(&app.take_effects()[..], [Effect::Start { directory, .. }] if *directory == here())
    );
}

#[test]
fn the_switcher_opens_the_folder_dialog_and_a_dialog_that_cannot_show_says_so() {
    let mut app = unchosen();
    app.take_effects();
    intents::frame(&mut app, FrameIntent::OpenProjectSwitcher);
    assert_eq!(app.picker.kind(), Some(PickerKind::Project));
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef(projects::CHOOSE_FOLDER.to_owned())),
    );
    assert!(matches!(&app.take_effects()[..], [Effect::ChooseProject]));
    app.on(Event::ProjectChosen(Err(failed("no dialog could show"))));
    assert!(
        matches!(&app.composer.phase, SendPhase::Failed { cause } if cause.contains("no dialog"))
    );
}

#[test]
fn the_home_directory_and_unchosen_folders_are_never_the_project() {
    let home = here();
    let default = home.join(DEFAULT_FOLDER);
    let gone = home.join("no-such-project-for-the-launch-test");
    assert_eq!(
        first_project(Some(home.clone()), &[home.clone()], &home, &default),
        None
    );
    assert_eq!(
        first_project(Some(gone.clone()), &[gone], &home, &default),
        None
    );
    let elsewhere = PathBuf::from("/");
    assert_eq!(
        first_project(Some(home.clone()), &[], &elsewhere, &default),
        None
    );
    assert_eq!(
        first_project(Some(home.clone()), &[home.clone()], &elsewhere, &default),
        Some(home)
    );
    assert!(default.ends_with(DEFAULT_FOLDER));
}
