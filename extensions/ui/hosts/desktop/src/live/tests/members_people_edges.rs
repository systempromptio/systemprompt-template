//! The Members destination's edges: Refresh reads the directory and nothing
//! else, and what the page holds (selection, search, group name) is let go
//! with the Messages state when the window signs out or the account changes.

use systemprompt_ui_views::business::MembersIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::members::messages::{self, MessagesEffect, MessagesEvent};
use super::super::members::people;
use super::members_people::{directory, effects, heard, model, opened};

fn held() -> super::super::LiveApp {
    let mut app = opened();
    heard(&mut app, MessagesEvent::Directory(Ok(directory())));
    for row in ["user:u-ada", "agent:scout"] {
        people::intent(
            &mut app,
            MembersIntent::ToggleSelect(RowRef(row.to_owned())),
        );
    }
    app.members.people.search.replace_text("ada");
    app.members.people.group_name.replace_text("launch");
    app.take_effects();
    app
}

fn is_let_go(app: &super::super::LiveApp) -> bool {
    let held = &app.members.people;
    held.chosen.is_empty()
        && held.search.text.is_empty()
        && held.group_name.text.is_empty()
        && !held.bad_name
}

#[test]
fn refresh_and_retry_read_the_directory_and_do_not_list_the_conversations() {
    for intent in [MembersIntent::Refresh, MembersIntent::Retry] {
        let mut app = held();
        people::intent(&mut app, intent);
        assert!(matches!(
            effects(&mut app).as_slice(),
            [MessagesEffect::Directory]
        ));
    }
}

#[test]
fn signing_out_lets_go_of_the_selection_the_search_and_the_directory() {
    let mut app = held();
    assert_eq!(model(&app).group.chosen, 2);
    app.signed_out(Ok(()));
    assert!(is_let_go(&app));
    assert!(app.members.messages.directory.is_none());
    assert_eq!(model(&app).group.chosen, 0);
}

#[test]
fn another_account_lets_go_of_what_the_first_chose() {
    let mut app = held();
    app.members.messages.owner = Some("the first account".to_owned());
    messages::follow_account(&mut app);
    assert!(is_let_go(&app));
    assert!(app.members.messages.directory.is_none());
}

#[test]
fn the_same_account_heard_again_keeps_what_was_chosen() {
    let mut app = held();
    messages::follow_account(&mut app);
    let owner = app.members.messages.owner.clone();
    messages::follow_account(&mut app);
    assert_eq!(app.members.messages.owner, owner);
    assert_eq!(model(&app).group.chosen, 2);
    assert!(!is_let_go(&app));
}
