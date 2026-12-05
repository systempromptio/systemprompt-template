//! The window with no folder chosen: nothing stands in for the project, no
//! list is read, a send asks for a folder and keeps its draft, and the
//! folder chosen becomes the project (NF-37).

use std::path::PathBuf;

use systemprompt_device::view::AccountStatus;
use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::composer::{ComposerIntent, SendPhase};
use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::{PickerIntent, PickerKind};
use systemprompt_ui_views::transcript::RowRef;

use super::super::launch::first_project;
use super::super::{Effect, Event, LiveApp, Start, intents, projects};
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

#[test]
fn a_launch_with_no_folder_reads_no_list() {
    let mut app = unchosen();
    assert!(app.project.is_none());
    assert!(!app.listing);
    let effects = app.take_effects();
    assert!(!effects.iter().any(|e| matches!(e, Effect::ListSessions(_))));
    assert!(effects.iter().any(|e| matches!(e, Effect::LoadModels)));
    assert_eq!(app.prefs().project, None);
}

#[test]
fn a_send_with_no_folder_asks_for_one_and_keeps_the_draft() {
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
fn the_home_directory_is_never_the_project_a_launch_opens_on() {
    let home = here();
    let gone = home.join("no-such-project-for-the-launch-test");
    assert_eq!(first_project(None, Some(home.clone()), &home), None);
    assert_eq!(first_project(None, Some(gone.clone()), &home), None);
    assert_eq!(first_project(Some(gone), None, &home), None);
    assert_eq!(
        first_project(Some(home.clone()), None, &home),
        Some(home.clone())
    );
    let elsewhere = PathBuf::from("/");
    assert_eq!(
        first_project(None, Some(home.clone()), &elsewhere),
        Some(home)
    );
}
