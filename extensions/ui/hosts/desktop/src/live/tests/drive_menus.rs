//! The editor's caret menus joined in the window: typing `/` at a block's
//! start opens the slash menu and Escape keeps it shut, typing `@` opens
//! the mention menu and a picked person's name is written in and leaves
//! as a push, and a table's header row switches in the replica.

use systemprompt_models::documents::client::DrivePerson;
use systemprompt_ui_views::components::editor::{
    BlockEditor, EditCommand, EditorLens, editor_view_with,
};
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::editor::EditorIntent;
use systemprompt_ui_views::transcript::RowRef;

use super::super::LiveApp;
use super::super::drive::edit::editor_intent;
use super::drive_desks::{Server, opened, pump, settle};

const ADA: &str = "3e4f5a6b-7c8d-4e9f-8a0b-1c2d3e4f5a6b";

const fn me(app: &LiveApp) -> &BlockEditor {
    &app.drive.ui.edit.editor
}

const fn me_mut(app: &mut LiveApp) -> &mut BlockEditor {
    &mut app.drive.ui.edit.editor
}

const LENS: EditorLens<LiveApp> = EditorLens {
    read: me,
    write: me_mut,
};

fn draw(app: &LiveApp, cx: &mut Cx<LiveApp>) -> El {
    let t = current().tokens(app.dark(cx.system_dark()));
    editor_view_with(t, &app.drive.ui.edit.editor, LENS)
}

// Why: the joined document with `typed` keyed in at the start of its text.
fn typed(server: &mut Server, typed: &[&str]) -> Runtime<LiveApp> {
    let mut app = opened("markdown", "text/markdown", server);
    let ada: DrivePerson = serde_json::from_value(serde_json::json!({
        "user_id": ADA, "name": "Ada"
    }))
    .unwrap_or_else(|e| panic!("{e}"));
    app.drive.actions.people = vec![ada];
    let mut rt = Runtime::new(app, draw, (900.0, 700.0), Env::new(false, 2.0));
    rt.check_live_only(false);
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("drive-doc-field", false));
    for _ in 0..10 {
        rt.frame(1.0 / 60.0);
    }
    for c in typed {
        rt.key(KeyEvent {
            key: Key::Text((*c).to_owned()),
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
    }
    rt.update(|app, _| settle(app));
    rt
}

#[test]
fn a_slash_at_a_block_start_opens_the_menu_and_escape_keeps_it_shut() {
    let mut server = Server::text();
    let mut rt = typed(&mut server, &["/"]);
    rt.update(|app, _| {
        let slash = app
            .drive
            .ui
            .edit
            .chrome
            .slash
            .as_ref()
            .map(|m| m.query.clone());
        assert_eq!(slash, Some(String::new()));
        editor_intent(app, EditorIntent::MenuClose);
        settle(app);
        assert!(app.drive.ui.edit.chrome.slash.is_none(), "it stays shut");
    });
}

#[test]
fn a_picked_person_is_written_in_as_a_mention_and_leaves_as_a_push() {
    let mut server = Server::text();
    let mut rt = typed(&mut server, &["@", "A"]);
    let mut pushed = 0;
    rt.update(|app, _| {
        let query = app
            .drive
            .ui
            .edit
            .chrome
            .mention
            .as_ref()
            .map(|m| m.query.clone());
        assert_eq!(query, Some("A".to_owned()));
        editor_intent(app, EditorIntent::PickPerson(RowRef(ADA.to_owned())));
        settle(app);
        let first = &me(app).doc().blocks()[0].cells[0];
        assert!(first.text.starts_with("@Ada"), "{}", first.text);
        pushed = pump(app, &mut server, &mut []);
    });
    assert!(pushed >= 1);
    let block = &server.doc.read_document().blocks[0];
    assert!(
        block.text().starts_with("@Ada"),
        "the name reaches the instance"
    );
}

#[test]
fn the_header_row_switches_on_the_table_in_the_replica() {
    let mut server = Server::text();
    let mut rt = typed(&mut server, &[]);
    rt.update(|app, _| {
        app.drive
            .ui
            .edit
            .editor
            .command(&EditCommand::InsertTable { rows: 2, cols: 2 });
        settle(app);
        pump(app, &mut server, &mut []);
    });
    let header = |server: &Server| {
        server
            .doc
            .read_document()
            .blocks
            .iter()
            .find_map(|b| b.table.as_ref().map(|t| t.header_rows))
    };
    let before = header(&server).unwrap_or_else(|| panic!("a table"));
    rt.update(|app, _| {
        editor_intent(app, EditorIntent::ToggleHeaderRow);
        settle(app);
        pump(app, &mut server, &mut []);
    });
    assert_ne!(header(&server), Some(before), "the header row switched");
}
