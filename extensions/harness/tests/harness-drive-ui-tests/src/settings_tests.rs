//! The settings pane words an unreadable folder choice apart from no choice.

use std::path::Path;

use systemprompt_harness::client::screen::drive::SyncFolder;
use systemprompt_harness::extension::SettingsError;
use systemprompt_harness::members::drive::DriveExtension;
use systemprompt_harness_views::drive::strings::settings as text;

#[test]
fn an_unreadable_choice_does_not_fall_back_to_the_default() {
    let error = SettingsError::NotAnObject {
        extension: DriveExtension::ID,
    };
    let folder = SyncFolder::resolve(Err(&error), Some(Path::new("/home/u/Documents/Drive")));
    assert_eq!(folder, SyncFolder::Unreadable);
    assert_eq!(folder.path(), None);
    assert!(folder.can_reset());
    assert_ne!(
        text::folder_state(&folder),
        text::folder_state(&SyncFolder::Unknown)
    );
}
