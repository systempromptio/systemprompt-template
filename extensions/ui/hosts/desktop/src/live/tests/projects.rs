//! The project switcher: the recent folders with Choose folder, a folder
//! chosen either way heading the recent list, and the list kept short.

use std::path::PathBuf;

use systemprompt_ui_views::frame::FrameIntent;
use systemprompt_ui_views::pickers::{PickerIntent, PickerKind, PickerList};
use systemprompt_ui_views::transcript::RowRef;

use super::super::projects::{CHOOSE_FOLDER, EMPTY_KEY, HOME_KEY, RECENT_PROJECTS};
use super::super::{Effect, Event, Page, intents};
use super::signed_in;

#[test]
fn the_switcher_lists_recent_folders_and_choose_folder_opens_the_dialog() {
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenProjectSwitcher);
    assert_eq!(app.picker.kind(), Some(PickerKind::Project));
    let PickerList::Ready(items) = app.picker_list() else {
        panic!("the switcher lists nothing");
    };
    assert_eq!(items.last().map(|i| i.id.as_str()), Some(CHOOSE_FOLDER));
    intents::picker(
        &mut app,
        PickerIntent::Choose(RowRef(CHOOSE_FOLDER.to_owned())),
    );
    assert!(matches!(&app.take_effects()[..], [Effect::ChooseProject]));
    let here = std::env::temp_dir();
    app.on(Event::ProjectChosen(Ok(Some(here.clone()))));
    assert_eq!(app.project, Some(here.clone()));
    assert_eq!(app.prefs().recent_projects, vec![here]);
}

#[test]
fn the_switcher_hangs_from_a_control_the_page_draws() {
    let mut app = signed_in();
    app.window.frame.width = 1200.0;
    app.page = Page::Home;
    intents::frame(&mut app, FrameIntent::OpenProjectSwitcher);
    assert_eq!(app.picker.opener(), Some(HOME_KEY));
    // Why: discard-ok: the test reopens the picker from the empty session.
    let _opener = app.picker.close();
    app.page = Page::Session;
    app.open = None;
    intents::frame(&mut app, FrameIntent::OpenProjectSwitcher);
    assert_eq!(app.picker.opener(), Some(EMPTY_KEY));
}

#[test]
fn a_recent_folder_chosen_becomes_the_project_and_heads_the_list() {
    let mut app = signed_in();
    let here = std::env::temp_dir();
    app.remember_project(here.clone());
    app.remember_project(PathBuf::from("/work/other"));
    let id = here.display().to_string();
    assert!(app.lists_project(&id));
    intents::picker(&mut app, PickerIntent::Choose(RowRef(id)));
    assert_eq!(app.project, Some(here.clone()));
    assert_eq!(app.recent_projects.first(), Some(&here));
    assert_eq!(app.recent_projects.len(), 2);
}

#[test]
fn the_recent_list_keeps_only_the_latest_folders() {
    let mut app = signed_in();
    for n in 0..RECENT_PROJECTS + 3 {
        app.remember_project(PathBuf::from(format!("/work/p{n}")));
    }
    assert_eq!(app.recent_projects.len(), RECENT_PROJECTS);
    let latest = PathBuf::from(format!("/work/p{}", RECENT_PROJECTS + 2));
    assert_eq!(app.recent_projects.first(), Some(&latest));
}
