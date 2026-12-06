//! A reply naming someone the document is not shared with waits while its
//! author may not share: Mod+Enter sends nothing, as the disabled Send says,
//! and the same reply goes once the author may share.

use systemprompt_models::documents::client::DrivePerson;
use systemprompt_ui_sections::drive::model::{Access, DocKind, DriveOpened};
use systemprompt_ui_views::drive::workspace::WorkspaceIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::drive::actions::DriveRequest;
use super::super::drive::ui::workspace_intent;
use super::super::{Effect, LiveApp};
use super::drive_join::DOC;
use super::drive_open_section::{COMMENT, read_open};

const GRACE: &str = "5a6b7c8d-9e0f-4a1b-8c2d-3e4f5a6b7c8d";

fn replying(access: Access) -> LiveApp {
    let mut app = read_open();
    let grace: DrivePerson = serde_json::from_value(serde_json::json!({
        "user_id": GRACE, "name": "Grace"
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    app.drive.actions.people = vec![grace];
    if let Some(reader) = app.drive.section.reader.as_mut() {
        reader.opened = Some(DriveOpened {
            id: RowRef(DOC.to_owned()),
            name: "Plan.md".to_owned(),
            kind: DocKind::Markdown,
            access,
            path: None,
            head: RowRef(DOC.to_owned()),
        });
    }
    workspace_intent(
        &mut app,
        WorkspaceIntent::ReplyTo(RowRef(COMMENT.to_owned())),
    );
    app.drive.ui.workspace.reply.edit.text = "Over to @Grace".to_owned();
    app.take_effects();
    app
}

fn replied(app: &mut LiveApp) -> bool {
    workspace_intent(app, WorkspaceIntent::SendReply);
    app.take_effects()
        .iter()
        .any(|e| matches!(e, Effect::DriveAction(DriveRequest::Reply { .. })))
}

#[test]
fn a_reply_to_someone_unshared_is_held_while_the_author_may_not_share() {
    let mut app = replying(Access::Comment);
    assert!(!replied(&mut app));
    assert!(app.drive.ui.workspace.reply.edit.text.contains("Grace"));
}

#[test]
fn the_same_reply_goes_when_the_author_may_share() {
    let mut app = replying(Access::Share);
    assert!(replied(&mut app));
}
